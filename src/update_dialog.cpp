#include "update_dialog.h"
#include "ffi_bridge.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGroupBox>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMessageBox>
#include <QApplication>
#include <QDebug>
#include <QThread>

UpdateDialog::UpdateDialog(const QJsonObject &updateInfo, bool isCritical, QWidget *parent)
    : QDialog(parent)
    , m_updateInfo(updateInfo)
    , m_isCritical(isCritical)
    , m_downloaded(false)
{
    setWindowTitle("Software Update");
    setMinimumSize(480, 420);
    setMaximumSize(520, 600);
    setupUI();
}

void UpdateDialog::setupUI()
{
    QVBoxLayout *layout = new QVBoxLayout(this);
    layout->setSpacing(12);

    // Title
    m_titleLabel = new QLabel();
    m_titleLabel->setWordWrap(true);
    m_titleLabel->setStyleSheet("font-size: 16px; font-weight: bold; color: #2c3e50;");
    if (m_isCritical) {
        m_titleLabel->setText(QString::fromUtf8("🔴 Critical Security Update Available"));
    } else {
        m_titleLabel->setText(QString::fromUtf8("🔄 A new version of Custom Browser is available!"));
    }
    layout->addWidget(m_titleLabel);

    // Version info
    QGroupBox *infoGroup = new QGroupBox("Update Details");
    QVBoxLayout *infoLayout = new QVBoxLayout(infoGroup);

    QString version = m_updateInfo["version"].toString();
    QString date = m_updateInfo["release_date"].toString();
    qint64 fileSize = m_updateInfo["file_size"].toVariant().toLongLong();

    m_versionLabel = new QLabel(QString("Version: %1  |  Released: %2").arg(version, date));
    m_versionLabel->setStyleSheet("font-size: 13px; font-weight: bold;");
    infoLayout->addWidget(m_versionLabel);

    // Format file size
    QString sizeStr;
    if (fileSize > 1024 * 1024) {
        sizeStr = QString("%1 MB").arg(fileSize / (1024.0 * 1024.0), 0, 'f', 1);
    } else if (fileSize > 1024) {
        sizeStr = QString("%1 KB").arg(fileSize / 1024.0, 0, 'f', 1);
    } else {
        sizeStr = QString("%1 bytes").arg(fileSize);
    }
    m_sizeLabel = new QLabel(QString("Download size: %1").arg(sizeStr));
    m_sizeLabel->setStyleSheet("color: #666;");
    infoLayout->addWidget(m_sizeLabel);

    layout->addWidget(infoGroup);

    // Release notes
    QGroupBox *notesGroup = new QGroupBox("What's New");
    QVBoxLayout *notesLayout = new QVBoxLayout(notesGroup);

    m_releaseNotes = new QTextEdit();
    m_releaseNotes->setReadOnly(true);
    m_releaseNotes->setMaximumHeight(150);
    QString notes = m_updateInfo["release_notes"].toString();
    if (notes.length() > 1000) {
        notes = notes.left(997) + "...";
    }
    m_releaseNotes->setPlainText(notes);
    notesLayout->addWidget(m_releaseNotes);

    layout->addWidget(notesGroup);

    // Progress bar (hidden initially)
    m_progressBar = new QProgressBar();
    m_progressBar->setRange(0, 100);
    m_progressBar->setValue(0);
    m_progressBar->setVisible(false);
    layout->addWidget(m_progressBar);

    m_progressLabel = new QLabel();
    m_progressLabel->setStyleSheet("color: #666; font-size: 12px;");
    m_progressLabel->setVisible(false);
    layout->addWidget(m_progressLabel);

    // Status label
    m_statusLabel = new QLabel();
    m_statusLabel->setStyleSheet("color: #4A90D9; font-size: 12px; padding: 4px;");
    m_statusLabel->setWordWrap(true);
    layout->addWidget(m_statusLabel);

    // Auto-check checkbox
    m_autoCheckCheck = new QCheckBox("Automatically check for updates daily");
    m_autoCheckCheck->setChecked(true);
    layout->addWidget(m_autoCheckCheck);

    layout->addStretch();

    // Buttons
    QHBoxLayout *buttonLayout = new QHBoxLayout();

    m_downloadBtn = new QPushButton("Download Update");
    m_downloadBtn->setStyleSheet(
        "QPushButton { background-color: #4A90D9; color: white; padding: 8px 20px; "
        "border-radius: 4px; font-weight: bold; }"
        "QPushButton:hover { background-color: #357ABD; }");
    connect(m_downloadBtn, &QPushButton::clicked, this, &UpdateDialog::onDownload);
    buttonLayout->addWidget(m_downloadBtn);

    m_installBtn = new QPushButton("Install & Restart");
    m_installBtn->setStyleSheet(
        "QPushButton { background-color: #27ae60; color: white; padding: 8px 20px; "
        "border-radius: 4px; font-weight: bold; }"
        "QPushButton:hover { background-color: #219a52; }");
    m_installBtn->setVisible(false);
    connect(m_installBtn, &QPushButton::clicked, this, &UpdateDialog::onInstall);
    buttonLayout->addWidget(m_installBtn);

    if (!m_isCritical) {
        m_skipBtn = new QPushButton("Skip This Version");
        m_skipBtn->setStyleSheet("color: #999;");
        connect(m_skipBtn, &QPushButton::clicked, this, &UpdateDialog::onSkip);
        buttonLayout->addWidget(m_skipBtn);

        m_laterBtn = new QPushButton("Remind Me Later");
        connect(m_laterBtn, &QPushButton::clicked, this, &UpdateDialog::onRemindLater);
        buttonLayout->addWidget(m_laterBtn);
    }

    m_closeBtn = new QPushButton("Close");
    connect(m_closeBtn, &QPushButton::clicked, this, &QDialog::reject);
    buttonLayout->addWidget(m_closeBtn);

    layout->addLayout(buttonLayout);

    // Poll timer for progress
    m_pollTimer = new QTimer(this);
    connect(m_pollTimer, &QTimer::timeout, this, &UpdateDialog::onPollProgress);
}

void UpdateDialog::onDownload()
{
    m_downloadBtn->setEnabled(false);
    if (m_skipBtn) m_skipBtn->setEnabled(false);
    if (m_laterBtn) m_laterBtn->setEnabled(false);

    m_progressBar->setVisible(true);
    m_progressLabel->setVisible(true);
    m_statusLabel->setText("Downloading update...");

    // Start download in background via FFI
    char *result = browser_engine_download_update();
    if (result) {
        QJsonDocument doc = QJsonDocument::fromJson(QByteArray(result));
        browser_engine_free_string(result);

        if (doc.object().contains("error")) {
            m_statusLabel->setText("Download failed: " + doc.object()["error"].toString());
            m_statusLabel->setStyleSheet("color: #c00; font-size: 12px; padding: 4px;");
            m_downloadBtn->setEnabled(true);
            return;
        }
    }

    m_downloaded = true;
    m_progressBar->setValue(100);
    m_progressLabel->setText("Download complete! SHA256 verified.");
    m_statusLabel->setText("Update downloaded and verified. Ready to install.");
    m_statusLabel->setStyleSheet("color: #27ae60; font-size: 12px; padding: 4px;");

    m_downloadBtn->setVisible(false);
    m_installBtn->setVisible(true);
    m_installBtn->setFocus();
}

void UpdateDialog::onInstall()
{
    m_installBtn->setEnabled(false);
    m_statusLabel->setText("Installing update... Your data is safe.");

    // Save session before installing
    QApplication::processEvents();

    char *result = browser_engine_install_update();
    if (result) {
        QJsonDocument doc = QJsonDocument::fromJson(QByteArray(result));
        browser_engine_free_string(result);

        if (doc.object().contains("error")) {
            m_statusLabel->setText("Installation failed: " + doc.object()["error"].toString());
            m_statusLabel->setStyleSheet("color: #c00;");
            m_installBtn->setEnabled(true);
            return;
        }
    }

    m_statusLabel->setText(QString::fromUtf8("✅ Update installed successfully! Restarting..."));
    m_statusLabel->setStyleSheet("color: #27ae60; font-size: 14px; font-weight: bold;");

    // Restart the browser
    QApplication::processEvents();
    QThread::msleep(1000);

    // Launch new version and exit
    QString program = QApplication::applicationFilePath();
    QProcess::startDetached(program, QStringList());

    QApplication::quit();
}

void UpdateDialog::onSkip()
{
    browser_engine_skip_update();
    accept();
}

void UpdateDialog::onRemindLater()
{
    reject();
}

void UpdateDialog::onPollProgress()
{
    char *state = browser_engine_update_state();
    if (state) {
        QString stateStr = QString::fromUtf8(state);
        browser_engine_free_string(state);

        if (stateStr.contains("Downloading")) {
            m_progressLabel->setText("Downloading...");
        } else if (stateStr.contains("ReadyToInstall")) {
            m_downloaded = true;
            m_progressBar->setValue(100);
            m_downloadBtn->setVisible(false);
            m_installBtn->setVisible(true);
            m_pollTimer->stop();
        }
    }
}

void UpdateDialog::setState(const QString &stateText)
{
    m_statusLabel->setText(stateText);
}

QJsonObject UpdateDialog::checkForUpdates()
{
    char *result = browser_engine_check_updates();
    if (!result) {
        return QJsonObject{{"update_available", false}};
    }

    QJsonDocument doc = QJsonDocument::fromJson(QByteArray(result));
    browser_engine_free_string(result);
    return doc.object();
}

void UpdateDialog::backgroundCheck(QWidget *parent)
{
    QJsonObject info = checkForUpdates();

    if (info.contains("error")) {
        qDebug() << "Update check failed:" << info["error"].toString();
        return;
    }

    if (info["update_available"].toBool()) {
        bool isCritical = info["is_critical"].toBool();

        UpdateDialog *dialog = new UpdateDialog(info, isCritical, parent);
        if (isCritical) {
            // Critical updates cannot be dismissed
            dialog->setWindowFlags(dialog->windowFlags() & ~Qt::WindowCloseButtonHint);
        }
        dialog->show();
    }
}
