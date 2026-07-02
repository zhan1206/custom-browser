#ifndef UPDATE_DIALOG_H
#define UPDATE_DIALOG_H

#include <QDialog>
#include <QLabel>
#include <QProgressBar>
#include <QPushButton>
#include <QTextEdit>
#include <QCheckBox>
#include <QTimer>
#include <QJsonObject>

/**
 * UpdateDialog - Shows update notification and handles download/install
 *
 * Features:
 *   - Shows version info and release notes
 *   - Download progress with speed/size display
 *   - Install/Restart Later/Skip options
 *   - Critical update cannot be skipped
 *   - Auto-check on startup (configurable)
 */
class UpdateDialog : public QDialog
{
    Q_OBJECT

public:
    explicit UpdateDialog(const QJsonObject &updateInfo, bool isCritical, QWidget *parent = nullptr);

    /// Check if an update is available (static helper)
    static QJsonObject checkForUpdates();

    /// Start background update check (no UI unless update found)
    static void backgroundCheck(QWidget *parent);

private slots:
    void onDownload();
    void onInstall();
    void onSkip();
    void onRemindLater();
    void onPollProgress();

private:
    void setupUI();
    void setState(const QString &stateText);

    QLabel *m_titleLabel;
    QLabel *m_versionLabel;
    QLabel *m_sizeLabel;
    QTextEdit *m_releaseNotes;
    QProgressBar *m_progressBar;
    QLabel *m_progressLabel;
    QLabel *m_statusLabel;

    QPushButton *m_downloadBtn;
    QPushButton *m_installBtn;
    QPushButton *m_skipBtn;
    QPushButton *m_laterBtn;
    QPushButton *m_closeBtn;

    QCheckBox *m_autoCheckCheck;

    QTimer *m_pollTimer;
    QJsonObject m_updateInfo;
    bool m_isCritical;
    bool m_downloaded;
};

#endif // UPDATE_DIALOG_H
