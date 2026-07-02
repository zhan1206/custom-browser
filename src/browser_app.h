#ifndef BROWSER_APP_H
#define BROWSER_APP_H

#include <QObject>
#include <QString>

class MainWindow;

/**
 * BrowserApp - Main application controller
 * 
 * Manages the application lifecycle, engine initialization,
 * and coordinates between the UI and the Rust engine.
 */
class BrowserApp : public QObject
{
    Q_OBJECT

public:
    explicit BrowserApp(QObject *parent = nullptr);
    ~BrowserApp();
    
    /// Initialize the browser application
    void initialize(const QString &startUrl, bool privateMode,
                    bool noFirstRun = false, bool disableGpu = false);
    
    /// Show the main window
    void show();
    
    /// Initialize the Rust browser engine (static)
    static void initializeEngine();
    
    /// Shutdown the Rust browser engine (static)
    static void shutdownEngine();
    
    /// Create a new browser window (static helper)
    static void onNewWindowRequested(const QString &url);

private slots:
    void onNewWindowRequestedSlot(const QString &url);
    
private:
    MainWindow *m_mainWindow;
    bool m_privateMode;
    
    static BrowserApp *s_instance;
};

#endif // BROWSER_APP_H
