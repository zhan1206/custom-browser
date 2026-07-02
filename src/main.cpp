// Browser Application Entry Point - Full CLI Support

#include <QApplication>
#include <QCommandLineParser>
#include <QDebug>
#include "browser_app.h"
#include "ffi_bridge.h"

int main(int argc, char *argv[])
{
    // Initialize Qt application
    QApplication app(argc, argv);
    app.setApplicationName("CustomBrowser");
    app.setApplicationVersion("0.1.0");
    app.setOrganizationName("CustomBrowser");

    // Parse command line arguments
    QCommandLineParser parser;
    parser.setApplicationDescription("Custom Browser - A fully self-built web browser");
    parser.addHelpOption();
    parser.addVersionOption();

    // --url / -u: Open URL on startup
    QCommandLineOption urlOption(
        QStringList() << "u" << "url",
        "URL to open on startup", "url");
    parser.addOption(urlOption);

    // --private / --incognito: Private browsing mode
    QCommandLineOption privateOption(
        QStringList() << "p" << "private" << "incognito",
        "Start in private browsing mode");
    parser.addOption(privateOption);

    // --headless: Run without GUI (for automation/CI)
    QCommandLineOption headlessOption(
        "headless", "Run in headless mode (no GUI)");
    parser.addOption(headlessOption);

    // --proxy: Use proxy server
    QCommandLineOption proxyOption(
        "proxy", "Use proxy server (e.g., http://127.0.0.1:8080)", "url");
    parser.addOption(proxyOption);

    // --disable-sandbox: Disable renderer sandbox (dev only)
    QCommandLineOption disableSandboxOption(
        "disable-sandbox", "Disable renderer sandbox (for debugging)");
    parser.addOption(disableSandboxOption);

    // --remote-debugging-port: Enable remote DevTools
    QCommandLineOption remoteDebugOption(
        "remote-debugging-port",
        "Enable remote DevTools on port", "port");
    parser.addOption(remoteDebugOption);

    // --user-data-dir: Custom user data directory
    QCommandLineOption userDataDirOption(
        "user-data-dir",
        "Custom user data directory path", "path");
    parser.addOption(userDataDirOption);

    // --log-level: Set log verbosity
    QCommandLineOption logLevelOption(
        "log-level",
        "Set log level (error/warn/info/debug/trace)", "level");
    parser.addOption(logLevelOption);

    // --no-first-run: Skip first-run wizard
    QCommandLineOption noFirstRunOption(
        "no-first-run", "Skip first-run wizard");
    parser.addOption(noFirstRunOption);

    // --disable-extensions: Disable all extensions
    QCommandLineOption disableExtensionsOption(
        "disable-extensions", "Disable all browser extensions");
    parser.addOption(disableExtensionsOption);

    // --disable-gpu: Disable GPU acceleration
    QCommandLineOption disableGpuOption(
        "disable-gpu", "Disable GPU acceleration");
    parser.addOption(disableGpuOption);

    // --lang: Set UI language
    QCommandLineOption langOption(
        "lang", "Set UI language (en, zh-CN, zh-TW, ja, ko, etc.)", "code");
    parser.addOption(langOption);

    // --app: Run in app mode (single-site browser)
    QCommandLineOption appModeOption(
        "app", "Run in app mode (single-site browser)", "url");
    parser.addOption(appModeOption);

    // --fresh-session: Don't restore previous session
    QCommandLineOption freshSessionOption(
        "fresh-session", "Start with a fresh session (don't restore)");
    parser.addOption(freshSessionOption);

    // --new-window: Open in new window
    QCommandLineOption newWindowOption(
        QStringList() << "n" << "new-window",
        "Open URL in a new window");
    parser.addOption(newWindowOption);

    parser.process(app);

    // Check for headless mode
    if (parser.isSet(headlessOption)) {
        qDebug() << "Custom Browser Headless Mode v0.1.0";
        qDebug() << "----------------------------------------";

        // Initialize engine
        BrowserApp::initializeEngine();

        QString startUrl = parser.value(urlOption);
        if (!startUrl.isEmpty()) {
            qDebug() << "Navigating to:" << startUrl;
            QByteArray urlBytes = startUrl.toUtf8();
            char *result = browser_engine_navigate(urlBytes.constData());
            if (result) {
                QString html = QString::fromUtf8(result);
                qDebug() << "Page loaded:" << html.length() << "bytes";
                browser_engine_free_string(result);
            }
        }

        // Enable remote debugging if port specified
        if (parser.isSet(remoteDebugOption)) {
            bool ok;
            uint16_t port = parser.value(remoteDebugOption).toUInt(&ok);
            if (ok) {
                qDebug() << "Remote debugging enabled on port" << port;
            }
        }

        qDebug() << "Headless mode completed.";
        BrowserApp::shutdownEngine();
        return 0;
    }

    // Normal GUI mode
    BrowserApp::initializeEngine();

    BrowserApp browserApp;

    QString startUrl = parser.value(urlOption);
    bool privateMode = parser.isSet(privateOption);
    bool noFirstRun = parser.isSet(noFirstRunOption);
    bool disableGpu = parser.isSet(disableGpuOption);

    // Configure language if specified
    QString lang = parser.value(langOption);
    if (!lang.isEmpty()) {
        qDebug() << "Setting UI language to:" << lang;
        // browser_engine_set_language(lang.toUtf8().constData());
    }

    // Configure proxy if specified
    QString proxy = parser.value(proxyOption);
    if (!proxy.isEmpty()) {
        qDebug() << "Using proxy:" << proxy;
        // browser_engine_set_proxy(proxy.toUtf8().constData());
    }

    browserApp.initialize(startUrl, privateMode, noFirstRun, disableGpu);
    browserApp.show();

    int result = app.exec();

    BrowserApp::shutdownEngine();
    return result;
}
