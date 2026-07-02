#ifndef SETTINGS_DIALOG_H
#define SETTINGS_DIALOG_H

#include <QDialog>
#include <QLineEdit>
#include <QCheckBox>
#include <QComboBox>
#include <QPushButton>

/**
 * SettingsDialog - Browser settings
 * 
 * Settings include:
 * - Home page URL
 * - Search engine selection
 * - Download path
 * - Privacy & security toggles
 * - Theme selection (Light/Dark/System)
 */
class SettingsDialog : public QDialog
{
    Q_OBJECT
public:
    explicit SettingsDialog(QWidget *parent = nullptr);

signals:
    void themeChanged(const QString &theme);
    void searchEngineChanged(const QString &engineUrl);
    void trackerBlockingToggled(bool enabled);

private slots:
    void onBrowseDownloadPath();
    void onSave();
    void onCancel();

private:
    void setupUI();
    void loadSettings();
    void saveSettings();
    
    // General
    QLineEdit *m_homePageEdit;
    QComboBox *m_searchEngineCombo;
    QLineEdit *m_downloadPathEdit;
    QPushButton *m_browseButton;
    
    // Appearance
    QComboBox *m_themeCombo;
    
    // Privacy & Security
    QCheckBox *m_trackerBlockingCheck;
    QCheckBox *m_thirdPartyCookiesCheck;
    QCheckBox *m_httpsOnlyCheck;
    QCheckBox *m_doNotTrackCheck;
    
    // Cache
    QCheckBox *m_clearOnExitCheck;
    QPushButton *m_clearDataButton;
};

#endif // SETTINGS_DIALOG_H
