#include "settings_dialog.h"
#include "ffi_bridge.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QFormLayout>
#include <QGroupBox>
#include <QTabWidget>
#include <QLabel>
#include <QFileDialog>
#include <QMessageBox>
#include <QStandardPaths>
#include <QSettings>
#include <QDebug>

SettingsDialog::SettingsDialog(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle("Settings");
    resize(600, 500);
    setupUI();
    loadSettings();
}

void SettingsDialog::setupUI()
{
    QVBoxLayout *mainLayout = new QVBoxLayout(this);
    
    QTabWidget *tabs = new QTabWidget();
    
    // ============================================================
    // General Tab
    // ============================================================
    QWidget *generalTab = new QWidget();
    QFormLayout *generalLayout = new QFormLayout(generalTab);
    
    // Home page
    m_homePageEdit = new QLineEdit();
    m_homePageEdit->setPlaceholderText("about:blank");
    generalLayout->addRow("Home page:", m_homePageEdit);
    
    // Search engine
    m_searchEngineCombo = new QComboBox();
    m_searchEngineCombo->addItem("Google", "https://www.google.com/search?q=%s");
    m_searchEngineCombo->addItem("Bing", "https://www.bing.com/search?q=%s");
    m_searchEngineCombo->addItem("DuckDuckGo", "https://duckduckgo.com/?q=%s");
    m_searchEngineCombo->addItem("Baidu", "https://www.baidu.com/s?wd=%s");
    m_searchEngineCombo->setEditable(true);
    generalLayout->addRow("Search engine:", m_searchEngineCombo);
    
    // Download path
    QHBoxLayout *downloadLayout = new QHBoxLayout();
    m_downloadPathEdit = new QLineEdit();
    m_downloadPathEdit->setPlaceholderText(QStandardPaths::writableLocation(QStandardPaths::DownloadLocation));
    m_browseButton = new QPushButton("Browse...");
    connect(m_browseButton, &QPushButton::clicked, this, &SettingsDialog::onBrowseDownloadPath);
    downloadLayout->addWidget(m_downloadPathEdit);
    downloadLayout->addWidget(m_browseButton);
    generalLayout->addRow("Download path:", downloadLayout);
    
    tabs->addTab(generalTab, "General");
    
    // ============================================================
    // Appearance Tab
    // ============================================================
    QWidget *appearanceTab = new QWidget();
    QFormLayout *appearanceLayout = new QFormLayout(appearanceTab);
    
    m_themeCombo = new QComboBox();
    m_themeCombo->addItem("Light", "light");
    m_themeCombo->addItem("Dark", "dark");
    m_themeCombo->addItem("Follow System", "system");
    appearanceLayout->addRow("Theme:", m_themeCombo);
    
    tabs->addTab(appearanceTab, "Appearance");
    
    // ============================================================
    // Privacy & Security Tab
    // ============================================================
    QWidget *privacyTab = new QWidget();
    QVBoxLayout *privacyLayout = new QVBoxLayout(privacyTab);
    
    // Tracker blocking
    m_trackerBlockingCheck = new QCheckBox("Block known trackers and ads");
    m_trackerBlockingCheck->setChecked(true);
    privacyLayout->addWidget(m_trackerBlockingCheck);
    
    // Third-party cookies
    m_thirdPartyCookiesCheck = new QCheckBox("Block third-party cookies");
    m_thirdPartyCookiesCheck->setChecked(true);
    privacyLayout->addWidget(m_thirdPartyCookiesCheck);
    
    // HTTPS only
    m_httpsOnlyCheck = new QCheckBox("Always use HTTPS (when available)");
    m_httpsOnlyCheck->setChecked(false);
    privacyLayout->addWidget(m_httpsOnlyCheck);
    
    // Do Not Track
    m_doNotTrackCheck = new QCheckBox("Send \"Do Not Track\" request");
    m_doNotTrackCheck->setChecked(true);
    privacyLayout->addWidget(m_doNotTrackCheck);
    
    privacyLayout->addStretch();
    
    tabs->addTab(privacyTab, "Privacy & Security");
    
    // ============================================================
    // Data Tab
    // ============================================================
    QWidget *dataTab = new QWidget();
    QVBoxLayout *dataLayout = new QVBoxLayout(dataTab);
    
    m_clearOnExitCheck = new QCheckBox("Clear browsing data on exit");
    dataLayout->addWidget(m_clearOnExitCheck);
    
    m_clearDataButton = new QPushButton("Clear Browsing Data Now...");
    connect(m_clearDataButton, &QPushButton::clicked, this, [this]() {
        QMessageBox::StandardButton reply = QMessageBox::question(
            this, "Clear Browsing Data",
            "This will clear all browsing history, cookies, and cache.\n\nContinue?",
            QMessageBox::Yes | QMessageBox::No);
        if (reply == QMessageBox::Yes) {
            browser_engine_clear_browsing_data();
            QMessageBox::information(this, "Cleared", "Browsing data has been cleared.");
        }
    });
    dataLayout->addWidget(m_clearDataButton);
    dataLayout->addStretch();
    
    tabs->addTab(dataTab, "Data");
    
    mainLayout->addWidget(tabs);
    
    // ============================================================
    // Buttons
    // ============================================================
    QHBoxLayout *buttonLayout = new QHBoxLayout();
    buttonLayout->addStretch();
    
    QPushButton *cancelButton = new QPushButton("Cancel");
    connect(cancelButton, &QPushButton::clicked, this, &SettingsDialog::onCancel);
    buttonLayout->addWidget(cancelButton);
    
    QPushButton *saveButton = new QPushButton("Save");
    saveButton->setDefault(true);
    connect(saveButton, &QPushButton::clicked, this, &SettingsDialog::onSave);
    buttonLayout->addWidget(saveButton);
    
    mainLayout->addLayout(buttonLayout);
}

void SettingsDialog::loadSettings()
{
    QSettings settings("CustomBrowser", "Browser");
    
    m_homePageEdit->setText(settings.value("homePage", "about:blank").toString());
    
    QString searchEngine = settings.value("searchEngine", "https://www.google.com/search?q=%s").toString();
    int idx = m_searchEngineCombo->findData(searchEngine);
    if (idx >= 0) {
        m_searchEngineCombo->setCurrentIndex(idx);
    } else {
        m_searchEngineCombo->setEditText(searchEngine);
    }
    
    m_downloadPathEdit->setText(settings.value("downloadPath", "").toString());
    
    QString theme = settings.value("theme", "light").toString();
    int themeIdx = m_themeCombo->findData(theme);
    if (themeIdx >= 0) m_themeCombo->setCurrentIndex(themeIdx);
    
    m_trackerBlockingCheck->setChecked(settings.value("trackerBlocking", true).toBool());
    m_thirdPartyCookiesCheck->setChecked(settings.value("blockThirdPartyCookies", true).toBool());
    m_httpsOnlyCheck->setChecked(settings.value("httpsOnly", false).toBool());
    m_doNotTrackCheck->setChecked(settings.value("doNotTrack", true).toBool());
    m_clearOnExitCheck->setChecked(settings.value("clearOnExit", false).toBool());
}

void SettingsDialog::saveSettings()
{
    QSettings settings("CustomBrowser", "Browser");
    
    settings.setValue("homePage", m_homePageEdit->text());
    
    QString searchEngine = m_searchEngineCombo->currentData().toString();
    if (searchEngine.isEmpty()) {
        searchEngine = m_searchEngineCombo->currentText();
    }
    settings.setValue("searchEngine", searchEngine);
    emit searchEngineChanged(searchEngine);
    
    settings.setValue("downloadPath", m_downloadPathEdit->text());
    
    QString theme = m_themeCombo->currentData().toString();
    settings.setValue("theme", theme);
    emit themeChanged(theme);
    
    settings.setValue("trackerBlocking", m_trackerBlockingCheck->isChecked());
    emit trackerBlockingToggled(m_trackerBlockingCheck->isChecked());
    
    settings.setValue("blockThirdPartyCookies", m_thirdPartyCookiesCheck->isChecked());
    settings.setValue("httpsOnly", m_httpsOnlyCheck->isChecked());
    settings.setValue("doNotTrack", m_doNotTrackCheck->isChecked());
    settings.setValue("clearOnExit", m_clearOnExitCheck->isChecked());
    
    settings.sync();
    accept();
}

void SettingsDialog::onBrowseDownloadPath()
{
    QString dir = QFileDialog::getExistingDirectory(this, "Choose Download Directory",
        m_downloadPathEdit->text().isEmpty() 
            ? QStandardPaths::writableLocation(QStandardPaths::DownloadLocation)
            : m_downloadPathEdit->text());
    if (!dir.isEmpty()) {
        m_downloadPathEdit->setText(dir);
    }
}

void SettingsDialog::onSave()
{
    saveSettings();
}

void SettingsDialog::onCancel()
{
    reject();
}
