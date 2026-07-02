#ifndef MAIN_WINDOW_H
#define MAIN_WINDOW_H

#include <QMainWindow>
#include <QToolBar>
#include <QStatusBar>
#include <QProcess>
#include <QMap>
#include <QVector>
#include <QString>
#include <QSlider>
#include <QToolButton>
#include <QMenu>

class AddressBar;
class TabWidget;
class BookmarkBar;
class ProcessManager;
class FFIBridge;

/**
 * MainWindow - The primary browser window
 * 
 * Contains the toolbar, address bar, tab bar, bookmark bar, and rendering area.
 * Manages tab creation, navigation, and process lifecycle.
 */
class MainWindow : public QMainWindow
{
    Q_OBJECT

public:
    explicit MainWindow(QWidget *parent = nullptr);
    ~MainWindow();
    
    /// Navigate to a URL in the current tab
    void navigateToUrl(const QString &url);
    
    /// Create a new tab with the given URL
    int createNewTab(const QString &url = QString(), bool background = false);
    
    /// Set private browsing mode
    void setPrivateMode(bool enabled);
    
    /// Set dark theme
    void setDarkTheme(bool enabled);
    
    /// Get the current zoom level (percentage)
    int zoomLevel() const;
    
    /// Set zoom level
    void setZoomLevel(int percent);

public slots:
    void onUrlEntered(const QString &url);
    void onNewTab();
    void onCloseTab(int index);
    void onTabChanged(int index);
    void onBack();
    void onForward();
    void onRefresh();
    void onForceRefresh();
    void onHome();
    void onStop();
    
    void onBookmarkManager();
    void onHistoryPanel();
    void onDownloadManager();
    void onSettings();
    void onDevTools();
    
    void onZoomIn();
    void onZoomOut();
    void onZoomReset();
    
    void onAddBookmark();
    void onToggleBookmarkBar();
    
    void onRendererCrashed(uint32_t tabId);

private:
    void setupUI();
    void setupToolbar();
    void setupBookmarkBar();
    void setupMenuBar();
    void setupStatusBar();
    void setupConnections();
    void setupShortcuts();
    void applyTheme();
    
    void loadUrlInTab(int tabIndex, const QString &url, bool bypassCache = false);
    void updateNavigationButtons();
    void updateTabTitle(int tabIndex, const QString &title);
    void updateZoomDisplay();
    void updateContentZoom(int tabIndex);
    void saveSession();
    void restoreSession();
    void pushNavigationHistory(int tabIndex, const QString &url);
    
    // UI Components
    QToolBar *m_toolbar;
    QToolBar *m_bookmarkBar;
    AddressBar *m_addressBar;
    TabWidget *m_tabWidget;
    QStatusBar *m_statusBar;
    ProcessManager *m_processManager;
    
    // Navigation buttons
    QAction *m_backAction;
    QAction *m_forwardAction;
    QAction *m_refreshAction;
    QAction *m_homeAction;
    QAction *m_stopAction;
    
    // Zoom
    QAction *m_zoomOutAction;
    QAction *m_zoomInAction;
    QLabel *m_zoomLabel;
    
    // Bookmark
    QAction *m_addBookmarkAction;
    QAction *m_toggleBookmarkBarAction;
    
    // Theme & privacy
    bool m_darkTheme;
    bool m_privateMode;
    
    // Tab state
    struct TabState {
        QString currentUrl;
        QString title;
        bool isLoading;
        bool canGoBack;
        bool canGoForward;
        QVector<QString> backStack;
        QVector<QString> forwardStack;
        int zoomPercent;
        QScrollArea *renderArea;
        QLabel *contentLabel;
    };
    QMap<int, TabState> m_tabStates;
    
    // Session
    QString m_sessionFile;
    
    // Search engine
    QString m_searchEngineUrl;
    
    int m_currentTabIndex;
    int m_nextTabId;
    int m_currentZoom;
};

#endif // MAIN_WINDOW_H
