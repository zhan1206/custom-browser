#include "browser_app.h"
#include "main_window.h"
#include "update_dialog.h"
#include "ffi_bridge.h"
#include <QDebug>
#include <QSettings>
#include <QApplication>
#include <QTimer>

BrowserApp *BrowserApp::s_instance = nullptr;

BrowserApp::BrowserApp(QObject *parent)
    : QObject(parent)
    , m_mainWindow(nullptr)
    , m_privateMode(false)
{
    s_instance = this;
}

BrowserApp::~BrowserApp()
{
    delete m_mainWindow;
    s_instance = nullptr;
}

void BrowserApp::initialize(const QString &startUrl, bool privateMode,
                             bool noFirstRun, bool disableGpu)
{
    m_privateMode = privateMode;

    // Create main window
    m_mainWindow = new MainWindow();

    // Load settings (skip if noFirstRun)
    if (!noFirstRun) {
        QSettings settings("CustomBrowser", "Browser");
        QString theme = settings.value("theme", "light").toString();

        if (m_privateMode) {
            m_mainWindow->setPrivateMode(true);
        } else if (theme == "dark") {
            m_mainWindow->setDarkTheme(true);
        }
    } else if (m_privateMode) {
        m_mainWindow->setPrivateMode(true);
    }

    // Open start URL if provided
    if (!startUrl.isEmpty()) {
        m_mainWindow->navigateToUrl(startUrl);
    }

    // Background update check (delayed to not block startup)
    QSettings settings("CustomBrowser", "Browser");
    if (settings.value("checkUpdatesOnStartup", true).toBool()) {
        QTimer::singleShot(5000, m_mainWindow, [this]() {
            UpdateDialog::backgroundCheck(m_mainWindow);
        });
    }
}

void BrowserApp::show()
{
    if (m_mainWindow) {
        m_mainWindow->show();
    }
}

void BrowserApp::initializeEngine()
{
    qDebug() << "Initializing browser engine...";
    int result = browser_engine_init();
    if (result != 0) {
        qWarning() << "Failed to initialize browser engine!";
    } else {
        qDebug() << "Browser engine initialized successfully.";
        
        // Log version
        char *version = browser_engine_version();
        if (version) {
            qDebug() << "Engine version:" << version;
            browser_engine_free_string(version);
        }
    }
}

void BrowserApp::shutdownEngine()
{
    qDebug() << "Shutting down browser engine...";
    
    // Clear data on exit if configured
    QSettings settings("CustomBrowser", "Browser");
    if (settings.value("clearOnExit", false).toBool()) {
        browser_engine_clear_browsing_data();
    }
    
    browser_engine_shutdown();
}

void BrowserApp::onNewWindowRequested(const QString &url)
{
    if (s_instance) {
        s_instance->onNewWindowRequestedSlot(url);
    }
}

void BrowserApp::onNewWindowRequestedSlot(const QString &url)
{
    MainWindow *newWindow = new MainWindow();
    newWindow->navigateToUrl(url);
    newWindow->show();
}
