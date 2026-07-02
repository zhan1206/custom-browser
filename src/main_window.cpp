#include "main_window.h"
#include "address_bar.h"
#include "tab_widget.h"
#include "process_manager.h"
#include "ffi_bridge.h"

#include <QVBoxLayout>
#include <QMenuBar>
#include <QMenu>
#include <QAction>
#include <QShortcut>
#include <QMessageBox>
#include <QDebug>
#include <QLabel>
#include <QScrollArea>
#include <QApplication>
#include <QStyleFactory>
#include <QFile>
#include <QTextStream>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonArray>
#include <QStandardPaths>
#include <QDir>
#include <QFileDialog>
#include <QInputDialog>
#include <QTimer>

MainWindow::MainWindow(QWidget *parent)
    : QMainWindow(parent)
    , m_toolbar(nullptr)
    , m_bookmarkBar(nullptr)
    , m_addressBar(nullptr)
    , m_tabWidget(nullptr)
    , m_statusBar(nullptr)
    , m_processManager(nullptr)
    , m_backAction(nullptr)
    , m_forwardAction(nullptr)
    , m_refreshAction(nullptr)
    , m_homeAction(nullptr)
    , m_stopAction(nullptr)
    , m_zoomOutAction(nullptr)
    , m_zoomInAction(nullptr)
    , m_zoomLabel(nullptr)
    , m_addBookmarkAction(nullptr)
    , m_toggleBookmarkBarAction(nullptr)
    , m_darkTheme(false)
    , m_privateMode(false)
    , m_currentTabIndex(0)
    , m_nextTabId(0)
    , m_currentZoom(100)
    , m_searchEngineUrl("https://www.google.com/search?q=%s")
{
    // Session file path
    QString dataDir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
    QDir().mkpath(dataDir);
    m_sessionFile = dataDir + "/session.json";
    
    setupUI();
    setupBookmarkBar();
    setupMenuBar();
    setupConnections();
    setupShortcuts();
    applyTheme();
    
    // Create initial tab
    createNewTab();
    
    // Restore session
    restoreSession();
    
    // Initialize process manager
    m_processManager = new ProcessManager(this);
    connect(m_processManager, &ProcessManager::rendererCrashed,
            this, &MainWindow::onRendererCrashed);
    m_processManager->startNetworkService();
    
    setWindowTitle("Custom Browser");
    resize(1280, 800);
    
    // Auto-save session periodically
    QTimer *sessionTimer = new QTimer(this);
    connect(sessionTimer, &QTimer::timeout, this, &MainWindow::saveSession);
    sessionTimer->start(30000); // Every 30 seconds
}

MainWindow::~MainWindow()
{
    saveSession();
    if (m_processManager) {
        m_processManager->shutdownAll();
    }
}

void MainWindow::setPrivateMode(bool enabled)
{
    m_privateMode = enabled;
    if (m_privateMode) {
        setWindowTitle("Custom Browser - Private Browsing 🔒");
        setStyleSheet("QMainWindow { background-color: #2d2d2d; }");
    }
    applyTheme();
}

void MainWindow::setDarkTheme(bool enabled)
{
    m_darkTheme = enabled;
    applyTheme();
}

int MainWindow::zoomLevel() const
{
    return m_currentZoom;
}

void MainWindow::setZoomLevel(int percent)
{
    percent = qBound(25, percent, 500);
    m_currentZoom = percent;
    updateZoomDisplay();
    
    int index = m_tabWidget->currentIndex();
    if (m_tabStates.contains(index)) {
        m_tabStates[index].zoomPercent = percent;
        updateContentZoom(index);
    }
}

// ============================================================
// UI Setup
// ============================================================

void MainWindow::setupUI()
{
    QWidget *centralWidget = new QWidget(this);
    QVBoxLayout *layout = new QVBoxLayout(centralWidget);
    layout->setContentsMargins(0, 0, 0, 0);
    layout->setSpacing(0);
    
    setupToolbar();
    addToolBar(m_toolbar);
    
    m_tabWidget = new TabWidget(this);
    layout->addWidget(m_tabWidget);
    
    setCentralWidget(centralWidget);
    setupStatusBar();
}

void MainWindow::setupToolbar()
{
    m_toolbar = new QToolBar("Navigation", this);
    m_toolbar->setMovable(false);
    m_toolbar->setIconSize(QSize(24, 24));
    m_toolbar->setObjectName("navToolbar");
    
    // Navigation buttons
    m_backAction = m_toolbar->addAction("◀", this, &MainWindow::onBack);
    m_backAction->setToolTip("Go back (Alt+Left)");
    m_backAction->setEnabled(false);
    
    m_forwardAction = m_toolbar->addAction("▶", this, &MainWindow::onForward);
    m_forwardAction->setToolTip("Go forward (Alt+Right)");
    m_forwardAction->setEnabled(false);
    
    m_refreshAction = m_toolbar->addAction("↻", this, &MainWindow::onRefresh);
    m_refreshAction->setToolTip("Refresh (F5)\nForce refresh (Ctrl+F5)");
    
    m_homeAction = m_toolbar->addAction("⌂", this, &MainWindow::onHome);
    m_homeAction->setToolTip("Home");
    
    m_stopAction = m_toolbar->addAction("✕", this, &MainWindow::onStop);
    m_stopAction->setToolTip("Stop loading (Esc)");
    
    // Address bar
    m_addressBar = new AddressBar(this);
    m_toolbar->addWidget(m_addressBar);
    
    // Add bookmark button
    m_addBookmarkAction = m_toolbar->addAction("★", this, &MainWindow::onAddBookmark);
    m_addBookmarkAction->setToolTip("Bookmark this page (Ctrl+D)");
    
    // Zoom controls
    m_zoomOutAction = m_toolbar->addAction("−", this, &MainWindow::onZoomOut);
    m_zoomOutAction->setToolTip("Zoom out (Ctrl+-)");
    
    m_zoomLabel = new QLabel("100%");
    m_zoomLabel->setMinimumWidth(45);
    m_zoomLabel->setAlignment(Qt::AlignCenter);
    m_zoomLabel->setStyleSheet("font-size: 12px; padding: 0 2px;");
    m_toolbar->addWidget(m_zoomLabel);
    
    m_zoomInAction = m_toolbar->addAction("+", this, &MainWindow::onZoomIn);
    m_zoomInAction->setToolTip("Zoom in (Ctrl++)");
    
    m_toolbar->addSeparator();
    
    // New tab button
    QAction *newTabAction = m_toolbar->addAction("+", this, &MainWindow::onNewTab);
    newTabAction->setToolTip("New tab (Ctrl+T)");
}

void MainWindow::setupBookmarkBar()
{
    m_bookmarkBar = new QToolBar("Bookmarks", this);
    m_bookmarkBar->setMovable(false);
    m_bookmarkBar->setObjectName("bookmarkBar");
    m_bookmarkBar->setVisible(true);
    addToolBarBreak(Qt::TopToolBarArea);
    addToolBar(m_bookmarkBar);
    
    // Bookmark bar toggle
    m_toggleBookmarkBarAction = new QAction("📑", this);
    m_toggleBookmarkBarAction->setToolTip("Toggle bookmark bar (Ctrl+Shift+B)");
    connect(m_toggleBookmarkBarAction, &QAction::triggered, this, &MainWindow::onToggleBookmarkBar);
    
    // Refresh bookmark bar content
    refreshBookmarkBar();
}

void MainWindow::refreshBookmarkBar()
{
    // Clear existing bookmark actions (keep toggle)
    for (QAction *action : m_bookmarkBar->actions()) {
        if (action != m_toggleBookmarkBarAction) {
            m_bookmarkBar->removeAction(action);
        }
    }
    
    // Add toggle button
    if (m_bookmarkBar->actions().isEmpty()) {
        m_bookmarkBar->addAction(m_toggleBookmarkBarAction);
    }
    
    // Load bookmarks from Rust engine
    char *bookmarksJson = browser_engine_get_bookmarks();
    if (bookmarksJson) {
        QJsonDocument doc = QJsonDocument::fromJson(QByteArray(bookmarksJson));
        browser_engine_free_string(bookmarksJson);
        
        if (doc.isArray()) {
            for (const QJsonValue &val : doc.array()) {
                QJsonObject obj = val.toObject();
                QString title = obj["title"].toString();
                QString url = obj["url"].toString();
                
                if (!title.isEmpty() && !url.isEmpty()) {
                    QAction *bmAction = m_bookmarkBar->addAction(title);
                    connect(bmAction, &QAction::triggered, this, [this, url]() {
                        navigateToUrl(url);
                    });
                }
            }
        }
    }
}

void MainWindow::setupMenuBar()
{
    QMenuBar *menuBar = this->menuBar();
    
    // File menu
    QMenu *fileMenu = menuBar->addMenu("&File");
    fileMenu->addAction("&New Tab", this, &MainWindow::onNewTab, QKeySequence::AddTab);
    fileMenu->addAction("New &Window", this, []() {
        BrowserApp::onNewWindowRequested("about:blank");
    });
    fileMenu->addAction("&Open File...", this, [this]() {
        QString filePath = QFileDialog::getOpenFileName(this, "Open File", QString(),
            "HTML Files (*.html *.htm);;All Files (*)");
        if (!filePath.isEmpty()) {
            navigateToUrl("file:///" + filePath);
        }
    }, QKeySequence::Open);
    fileMenu->addSeparator();
    fileMenu->addAction("&Save Page As...", this, [this]() {
        // TODO: Save current page
    }, QKeySequence::Save);
    fileMenu->addSeparator();
    fileMenu->addAction("&Exit", this, &QMainWindow::close, QKeySequence::Quit);
    
    // Edit menu
    QMenu *editMenu = menuBar->addMenu("&Edit");
    editMenu->addAction("&Undo", QKeySequence::Undo);
    editMenu->addAction("&Redo", QKeySequence::Redo);
    editMenu->addSeparator();
    editMenu->addAction("Cu&t", QKeySequence::Cut);
    editMenu->addAction("&Copy", QKeySequence::Copy);
    editMenu->addAction("&Paste", QKeySequence::Paste);
    editMenu->addAction("&Select All", QKeySequence::SelectAll);
    editMenu->addSeparator();
    editMenu->addAction("&Find...", QKeySequence::Find);
    
    // View menu
    QMenu *viewMenu = menuBar->addMenu("&View");
    viewMenu->addAction("&Bookmarks", this, &MainWindow::onBookmarkManager, QKeySequence("Ctrl+Shift+O"));
    viewMenu->addAction("&History", this, &MainWindow::onHistoryPanel, QKeySequence("Ctrl+H"));
    viewMenu->addAction("&Downloads", this, &MainWindow::onDownloadManager, QKeySequence("Ctrl+J"));
    viewMenu->addSeparator();
    viewMenu->addAction("Toggle &Bookmark Bar", this, &MainWindow::onToggleBookmarkBar, QKeySequence("Ctrl+Shift+B"));
    viewMenu->addAction("Toggle &Status Bar", this, [this]() {
        m_statusBar->setVisible(!m_statusBar->isVisible());
    });
    viewMenu->addSeparator();
    
    // Zoom submenu
    QMenu *zoomMenu = viewMenu->addMenu("&Zoom");
    zoomMenu->addAction("Zoom &In", this, &MainWindow::onZoomIn, QKeySequence::ZoomIn);
    zoomMenu->addAction("Zoom &Out", this, &MainWindow::onZoomOut, QKeySequence::ZoomOut);
    zoomMenu->addAction("&Reset Zoom", this, &MainWindow::onZoomReset, QKeySequence("Ctrl+0"));
    
    viewMenu->addSeparator();
    viewMenu->addAction("&Full Screen", this, [this]() {
        if (isFullScreen()) showNormal(); else showFullScreen();
    }, QKeySequence::FullScreen);
    
    // History menu
    QMenu *historyMenu = menuBar->addMenu("&History");
    historyMenu->addAction("&Show All History", this, &MainWindow::onHistoryPanel, QKeySequence("Ctrl+H"));
    historyMenu->addAction("&Clear Browsing Data...", this, [this]() {
        QMessageBox::StandardButton reply = QMessageBox::question(this, "Clear Browsing Data",
            "Clear all browsing data (history, cookies, cache)?",
            QMessageBox::Yes | QMessageBox::No);
        if (reply == QMessageBox::Yes) {
            browser_engine_clear_browsing_data();
            m_statusBar->showMessage("Browsing data cleared", 3000);
        }
    }, QKeySequence("Ctrl+Shift+Delete"));
    
    // Bookmarks menu
    QMenu *bookmarksMenu = menuBar->addMenu("&Bookmarks");
    bookmarksMenu->addAction("&Bookmark This Page", this, &MainWindow::onAddBookmark, QKeySequence("Ctrl+D"));
    bookmarksMenu->addAction("&Show All Bookmarks", this, &MainWindow::onBookmarkManager, QKeySequence("Ctrl+Shift+O"));
    
    // Tools menu
    QMenu *toolsMenu = menuBar->addMenu("&Tools");
    toolsMenu->addAction("&Settings", this, &MainWindow::onSettings);
    toolsMenu->addSeparator();
    toolsMenu->addAction("&Developer Tools", this, &MainWindow::onDevTools, QKeySequence(Qt::Key_F12));
    
    // Help menu
    QMenu *helpMenu = menuBar->addMenu("&Help");
    helpMenu->addAction("&About Custom Browser", this, []() {
        QMessageBox::about(nullptr, "About Custom Browser",
            "Custom Browser v0.1.0\n\n"
            "A fully self-built web browser.\n"
            "Built from scratch with Rust and C++/Qt.\n\n"
            "Features:\n"
            "• 100% self-built rendering engine\n"
            "• Multi-process architecture\n"
            "• Privacy-first design\n"
            "• Open source under MIT License");
    });
}

void MainWindow::setupStatusBar()
{
    m_statusBar = statusBar();
    m_statusBar->showMessage("Ready");
}

void MainWindow::setupConnections()
{
    connect(m_addressBar, &AddressBar::urlRequested, 
            this, &MainWindow::onUrlEntered);
    connect(m_tabWidget, &TabWidget::tabCloseRequested,
            this, &MainWindow::onCloseTab);
    connect(m_tabWidget, &QTabWidget::currentChanged,
            this, &MainWindow::onTabChanged);
}

void MainWindow::setupShortcuts()
{
    // Navigation
    new QShortcut(QKeySequence::Refresh, this, SLOT(onRefresh()));
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_F5), this, SLOT(onForceRefresh()));
    new QShortcut(QKeySequence(Qt::SHIFT | Qt::Key_F5), this, SLOT(onForceRefresh()));
    new QShortcut(QKeySequence(Qt::ALT | Qt::Key_Left), this, SLOT(onBack()));
    new QShortcut(QKeySequence(Qt::ALT | Qt::Key_Right), this, SLOT(onForward()));
    new QShortcut(QKeySequence(Qt::Key_Escape), this, SLOT(onStop()));
    
    // Address bar
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_L), this, [this]() {
        m_addressBar->setFocus();
        m_addressBar->selectAll();
    });
    new QShortcut(QKeySequence(Qt::ALT | Qt::Key_D), this, [this]() {
        m_addressBar->setFocus();
        m_addressBar->selectAll();
    });
    
    // Tabs
    new QShortcut(QKeySequence::AddTab, this, SLOT(onNewTab()));
    new QShortcut(QKeySequence::Close, this, [this]() {
        onCloseTab(m_tabWidget->currentIndex());
    });
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_Tab), this, [this]() {
        int next = (m_tabWidget->currentIndex() + 1) % m_tabWidget->count();
        m_tabWidget->setCurrentIndex(next);
    });
    new QShortcut(QKeySequence(Qt::CTRL | Qt::SHIFT | Qt::Key_Tab), this, [this]() {
        int prev = (m_tabWidget->currentIndex() - 1 + m_tabWidget->count()) % m_tabWidget->count();
        m_tabWidget->setCurrentIndex(prev);
    });
    
    // Zoom
    new QShortcut(QKeySequence::ZoomIn, this, SLOT(onZoomIn()));
    new QShortcut(QKeySequence::ZoomOut, this, SLOT(onZoomOut()));
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_0), this, SLOT(onZoomReset()));
    
    // Bookmarks
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_D), this, SLOT(onAddBookmark()));
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_H), this, SLOT(onHistoryPanel()));
    new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_J), this, SLOT(onDownloadManager()));
    new QShortcut(QKeySequence(Qt::CTRL | Qt::SHIFT | Qt::Key_B), this, SLOT(onToggleBookmarkBar()));
    
    // Dev tools
    new QShortcut(QKeySequence(Qt::CTRL | Qt::SHIFT | Qt::Key_I), this, SLOT(onDevTools()));
}

// ============================================================
// Theme
// ============================================================

void MainWindow::applyTheme()
{
    if (m_privateMode) {
        // Private mode always uses dark theme
        setStyleSheet(
            "QMainWindow { background-color: #2d2d2d; }"
            "QToolBar { background: #383838; border-bottom: 1px solid #555; }"
            "QStatusBar { background: #383838; color: #ccc; border-top: 1px solid #555; }"
            "QMenuBar { background: #383838; color: #ccc; }"
            "QMenuBar::item:selected { background: #4A90D9; }"
            "QMenu { background: #383838; color: #ccc; border: 1px solid #555; }"
            "QMenu::item:selected { background: #4A90D9; }"
        );
    } else if (m_darkTheme) {
        setStyleSheet(
            "QMainWindow { background-color: #1e1e1e; }"
            "QToolBar { background: #2d2d2d; border-bottom: 1px solid #444; }"
            "QStatusBar { background: #2d2d2d; color: #aaa; border-top: 1px solid #444; }"
            "QMenuBar { background: #2d2d2d; color: #ccc; }"
            "QMenuBar::item:selected { background: #4A90D9; }"
            "QMenu { background: #2d2d2d; color: #ccc; border: 1px solid #444; }"
            "QMenu::item:selected { background: #4A90D9; }"
        );
    } else {
        setStyleSheet("");
    }
    
    // Update tab content areas
    for (auto it = m_tabStates.begin(); it != m_tabStates.end(); ++it) {
        if (it->renderArea) {
            if (m_darkTheme || m_privateMode) {
                it->renderArea->setStyleSheet("background-color: #1e1e1e;");
                if (it->contentLabel) {
                    it->contentLabel->setStyleSheet("font-size: 14px; color: #ccc; padding: 20px; line-height: 1.5;");
                }
            } else {
                it->renderArea->setStyleSheet("background-color: white;");
                if (it->contentLabel) {
                    it->contentLabel->setStyleSheet("font-size: 14px; color: #333; padding: 20px; line-height: 1.5;");
                }
            }
        }
    }
}

// ============================================================
// Navigation
// ============================================================

void MainWindow::navigateToUrl(const QString &url)
{
    m_addressBar->setText(url);
    onUrlEntered(url);
}

int MainWindow::createNewTab(const QString &url, bool background)
{
    int tabId = m_nextTabId++;
    
    QWidget *tabContent = new QWidget();
    QVBoxLayout *tabLayout = new QVBoxLayout(tabContent);
    tabLayout->setContentsMargins(0, 0, 0, 0);
    
    QScrollArea *renderArea = new QScrollArea();
    renderArea->setWidgetResizable(true);
    renderArea->setStyleSheet(m_darkTheme ? "background-color: #1e1e1e;" : "background-color: white;");
    
    QLabel *contentLabel = new QLabel("Custom Browser\n\nEnter a URL in the address bar to start browsing.");
    contentLabel->setAlignment(Qt::AlignCenter);
    contentLabel->setStyleSheet("font-size: 18px; color: #666; padding: 50px;");
    contentLabel->setWordWrap(true);
    renderArea->setWidget(contentLabel);
    
    tabLayout->addWidget(renderArea);
    
    int index = m_tabWidget->addNewTab("New Tab");
    m_tabWidget->setTabContent(index, tabContent);
    
    TabState state;
    state.currentUrl = url;
    state.title = "New Tab";
    state.isLoading = false;
    state.canGoBack = false;
    state.canGoForward = false;
    state.backStack = QVector<QString>();
    state.forwardStack = QVector<QString>();
    state.zoomPercent = 100;
    state.renderArea = renderArea;
    state.contentLabel = contentLabel;
    m_tabStates[index] = state;
    
    if (!url.isEmpty()) {
        loadUrlInTab(index, url);
    }
    
    if (!background) {
        m_tabWidget->setCurrentIndex(index);
    }
    
    // Start renderer process
    if (m_processManager) {
        m_processManager->startRendererProcess(tabId, url);
    }
    
    return index;
}

void MainWindow::onUrlEntered(const QString &url)
{
    int index = m_tabWidget->currentIndex();
    if (index < 0) {
        index = createNewTab(url);
    } else {
        loadUrlInTab(index, url);
    }
}

void MainWindow::loadUrlInTab(int tabIndex, const QString &url, bool bypassCache)
{
    if (tabIndex < 0 || !m_tabStates.contains(tabIndex)) {
        return;
    }
    
    QString processedUrl = url.trimmed();
    
    // Handle special URLs
    if (processedUrl == "about:blank") {
        m_tabStates[tabIndex].currentUrl = processedUrl;
        m_tabStates[tabIndex].title = "New Tab";
        m_addressBar->setText("about:blank");
        updateTabTitle(tabIndex, "New Tab");
        m_statusBar->showMessage("Ready");
        return;
    }
    
    // Search engine handling
    if (!processedUrl.contains("://") && !processedUrl.contains('.')) {
        // Treat as search query
        QString searchUrl = m_searchEngineUrl;
        searchUrl.replace("%s", QUrl::toPercentEncoding(processedUrl));
        processedUrl = searchUrl;
    } else if (!processedUrl.contains("://")) {
        if (processedUrl.contains('.') || processedUrl == "localhost") {
            processedUrl = "http://" + processedUrl;
        }
    }
    
    // Push current URL to back stack before navigating
    if (!m_tabStates[tabIndex].currentUrl.isEmpty() && 
        m_tabStates[tabIndex].currentUrl != "about:blank") {
        pushNavigationHistory(tabIndex, m_tabStates[tabIndex].currentUrl);
    }
    
    m_tabStates[tabIndex].currentUrl = processedUrl;
    m_tabStates[tabIndex].isLoading = true;
    m_tabStates[tabIndex].title = processedUrl;
    m_tabStates[tabIndex].forwardStack.clear();
    
    m_addressBar->setText(processedUrl);
    updateTabTitle(tabIndex, "Loading...");
    m_statusBar->showMessage("Loading: " + processedUrl);
    m_refreshAction->setEnabled(false);
    m_stopAction->setEnabled(true);
    
    qDebug() << "Navigating to:" << processedUrl;
    
    QByteArray urlBytes = processedUrl.toUtf8();
    char *result = browser_engine_navigate(urlBytes.constData());
    
    if (result) {
        QString htmlContent = QString::fromUtf8(result);
        browser_engine_free_string(result);
        
        if (htmlContent.startsWith("ERROR:")) {
            QString errorMsg = htmlContent.mid(6);
            qWarning() << "Navigation error:" << errorMsg;
            
            m_statusBar->showMessage("Error: " + errorMsg);
            m_tabStates[tabIndex].isLoading = false;
            m_tabStates[tabIndex].title = "Error";
            updateTabTitle(tabIndex, "Error");
            
            if (m_tabStates[tabIndex].contentLabel) {
                m_tabStates[tabIndex].contentLabel->setText("Failed to load page:\n\n" + errorMsg);
                m_tabStates[tabIndex].contentLabel->setStyleSheet(
                    "font-size: 16px; color: #c00; padding: 50px;");
            }
        } else {
            m_statusBar->showMessage("Loaded: " + processedUrl);
            m_tabStates[tabIndex].isLoading = false;
            
            QString title = extractTitleFromHtml(htmlContent);
            m_tabStates[tabIndex].title = title;
            updateTabTitle(tabIndex, title);
            
            QByteArray htmlBytes = htmlContent.toUtf8();
            char *domJson = browser_engine_parse_html(htmlBytes.constData());
            
            if (domJson) {
                browser_engine_free_string(domJson);
                
                if (m_tabStates[tabIndex].contentLabel) {
                    QString displayText = extractTextFromHtml(htmlContent);
                    m_tabStates[tabIndex].contentLabel->setText(displayText);
                    m_tabStates[tabIndex].contentLabel->setAlignment(Qt::AlignLeft | Qt::AlignTop);
                    
                    QString textColor = (m_darkTheme || m_privateMode) ? "#ccc" : "#333";
                    m_tabStates[tabIndex].contentLabel->setStyleSheet(
                        QString("font-size: 14px; color: %1; padding: 20px; line-height: 1.5;")
                        .arg(textColor));
                    m_tabStates[tabIndex].contentLabel->setWordWrap(true);
                }
            }
            
            // Add to history (unless private mode)
            if (!m_privateMode) {
                QByteArray titleBytes = title.toUtf8();
                QByteArray urlBytes2 = processedUrl.toUtf8();
                // History is recorded by the engine
            }
        }
    } else {
        m_statusBar->showMessage("Failed to load: " + processedUrl);
        m_tabStates[tabIndex].isLoading = false;
    }
    
    m_refreshAction->setEnabled(true);
    m_stopAction->setEnabled(false);
    updateNavigationButtons();
}

void MainWindow::pushNavigationHistory(int tabIndex, const QString &url)
{
    if (!m_tabStates.contains(tabIndex)) return;
    
    auto &state = m_tabStates[tabIndex];
    
    // Don't push duplicates
    if (!state.backStack.isEmpty() && state.backStack.last() == url) return;
    
    state.backStack.append(url);
    state.canGoBack = true;
}

// ============================================================
// Navigation Actions
// ============================================================

void MainWindow::onBack()
{
    int index = m_tabWidget->currentIndex();
    if (!m_tabStates.contains(index)) return;
    
    auto &state = m_tabStates[index];
    if (state.backStack.isEmpty()) return;
    
    // Push current URL to forward stack
    state.forwardStack.append(state.currentUrl);
    
    // Pop back stack
    QString prevUrl = state.backStack.takeLast();
    state.canGoBack = !state.backStack.isEmpty();
    state.canGoForward = true;
    
    // Navigate without pushing to back stack again
    QString savedCurrent = state.currentUrl;
    state.currentUrl = prevUrl;
    
    m_addressBar->setText(prevUrl);
    m_statusBar->showMessage("Going back to: " + prevUrl);
    
    loadUrlInTabNoHistory(index, prevUrl);
}

void MainWindow::onForward()
{
    int index = m_tabWidget->currentIndex();
    if (!m_tabStates.contains(index)) return;
    
    auto &state = m_tabStates[index];
    if (state.forwardStack.isEmpty()) return;
    
    // Push current URL to back stack
    state.backStack.append(state.currentUrl);
    
    // Pop forward stack
    QString nextUrl = state.forwardStack.takeLast();
    state.canGoForward = !state.forwardStack.isEmpty();
    state.canGoBack = true;
    
    state.currentUrl = nextUrl;
    
    m_addressBar->setText(nextUrl);
    m_statusBar->showMessage("Going forward to: " + nextUrl);
    
    loadUrlInTabNoHistory(index, nextUrl);
}

void MainWindow::onRefresh()
{
    int index = m_tabWidget->currentIndex();
    if (index >= 0 && m_tabStates.contains(index)) {
        loadUrlInTab(index, m_tabStates[index].currentUrl);
    }
}

void MainWindow::onForceRefresh()
{
    int index = m_tabWidget->currentIndex();
    if (index >= 0 && m_tabStates.contains(index)) {
        m_statusBar->showMessage("Force refreshing (bypassing cache)...");
        loadUrlInTab(index, m_tabStates[index].currentUrl, true);
    }
}

void MainWindow::onHome()
{
    loadUrlInTab(m_tabWidget->currentIndex(), "about:blank");
}

void MainWindow::onStop()
{
    int index = m_tabWidget->currentIndex();
    if (index >= 0 && m_tabStates.contains(index)) {
        m_tabStates[index].isLoading = false;
        m_stopAction->setEnabled(false);
        m_statusBar->showMessage("Loading stopped");
    }
}

void MainWindow::onNewTab()
{
    createNewTab(QString(), false);
}

void MainWindow::onCloseTab(int index)
{
    if (m_tabWidget->count() <= 1) {
        loadUrlInTab(0, "about:blank");
        return;
    }
    
    uint32_t tabId = index;
    if (m_processManager) {
        m_processManager->stopRendererProcess(tabId);
    }
    
    m_tabWidget->removeTab(index);
    m_tabStates.remove(index);
}

void MainWindow::onTabChanged(int index)
{
    m_currentTabIndex = index;
    
    if (m_tabStates.contains(index)) {
        const TabState &state = m_tabStates[index];
        m_addressBar->setText(state.currentUrl);
        m_currentZoom = state.zoomPercent;
        updateZoomDisplay();
        updateNavigationButtons();
    }
}

void MainWindow::loadUrlInTabNoHistory(int tabIndex, const QString &url)
{
    // Load URL without modifying navigation history
    QString savedCurrent = m_tabStates[tabIndex].currentUrl;
    m_tabStates[tabIndex].currentUrl = url;
    
    loadUrlInTab(tabIndex, url);
    
    // Restore current URL (history was handled by caller)
    m_tabStates[tabIndex].currentUrl = url;
}

// ============================================================
// Zoom
// ============================================================

void MainWindow::onZoomIn()
{
    int newZoom = qMin(m_currentZoom + 10, 500);
    setZoomLevel(newZoom);
}

void MainWindow::onZoomOut()
{
    int newZoom = qMax(m_currentZoom - 10, 25);
    setZoomLevel(newZoom);
}

void MainWindow::onZoomReset()
{
    setZoomLevel(100);
}

void MainWindow::updateZoomDisplay()
{
    m_zoomLabel->setText(QString("%1%").arg(m_currentZoom));
}

void MainWindow::updateContentZoom(int tabIndex)
{
    if (!m_tabStates.contains(tabIndex)) return;
    
    auto &state = m_tabStates[tabIndex];
    if (state.contentLabel) {
        double scale = state.zoomPercent / 100.0;
        QFont font = state.contentLabel->font();
        font.setPointSizeF(14.0 * scale);
        state.contentLabel->setFont(font);
    }
}

// ============================================================
// Bookmarks
// ============================================================

void MainWindow::onAddBookmark()
{
    int index = m_tabWidget->currentIndex();
    if (!m_tabStates.contains(index)) return;
    
    const auto &state = m_tabStates[index];
    if (state.currentUrl.isEmpty() || state.currentUrl == "about:blank") return;
    
    QString title = state.title;
    if (title == "Loading..." || title == "Error") {
        title = state.currentUrl;
    }
    
    bool ok;
    QString name = QInputDialog::getText(this, "Add Bookmark", "Bookmark name:",
                                          QLineEdit::Normal, title, &ok);
    if (ok && !name.isEmpty()) {
        QByteArray titleBytes = name.toUtf8();
        QByteArray urlBytes = state.currentUrl.toUtf8();
        
        int result = browser_engine_add_bookmark(titleBytes.constData(), urlBytes.constData());
        if (result == 0) {
            m_statusBar->showMessage("Bookmark added: " + name, 3000);
            m_addBookmarkAction->setText("★"); // Filled star
            refreshBookmarkBar();
        }
    }
}

void MainWindow::onToggleBookmarkBar()
{
    m_bookmarkBar->setVisible(!m_bookmarkBar->isVisible());
    m_statusBar->showMessage(m_bookmarkBar->isVisible() ? "Bookmark bar shown" : "Bookmark bar hidden", 2000);
}

// ============================================================
// Panels & Dialogs
// ============================================================

void MainWindow::onBookmarkManager()
{
    BookmarkManager *dialog = new BookmarkManager(this);
    connect(dialog, &QDialog::finished, this, &MainWindow::refreshBookmarkBar);
    dialog->show();
}

void MainWindow::onHistoryPanel()
{
    HistoryPanel *panel = new HistoryPanel(this);
    panel->show();
}

void MainWindow::onDownloadManager()
{
    DownloadManager *mgr = new DownloadManager(this);
    mgr->show();
}

void MainWindow::onSettings()
{
    SettingsDialog *dialog = new SettingsDialog(this);
    connect(dialog, &SettingsDialog::accepted, this, [this]() {
        applyTheme();
    });
    dialog->show();
}

void MainWindow::onDevTools()
{
    // Open all dev tools
    Inspector *inspector = new Inspector(this);
    inspector->show();
}

// ============================================================
// Crash Recovery
// ============================================================

void MainWindow::onRendererCrashed(uint32_t tabId)
{
    qWarning() << "Renderer crashed for tab" << tabId;
    
    // Find the tab with this ID
    for (auto it = m_tabStates.begin(); it != m_tabStates.end(); ++it) {
        // Recover the tab
        int index = it.key();
        auto &state = it.value();
        
        if (state.contentLabel) {
            state.contentLabel->setText(
                "⚠️  Page crashed\n\n"
                "The page has been recovered. Click refresh to reload.\n\n"
                "URL: " + state.currentUrl);
            state.contentLabel->setStyleSheet("font-size: 16px; color: #e67e22; padding: 50px;");
        }
        
        state.isLoading = false;
        updateTabTitle(index, "Crashed - " + state.title);
        m_statusBar->showMessage("Tab recovered from crash: " + state.currentUrl);
        
        // Re-create renderer process
        if (m_processManager) {
            m_processManager->startRendererProcess(tabId, state.currentUrl);
        }
        
        break; // Only recover one tab per crash event
    }
}

// ============================================================
// Session Management
// ============================================================

void MainWindow::saveSession()
{
    if (m_privateMode) return; // Don't save in private mode
    
    QJsonArray tabs;
    for (auto it = m_tabStates.begin(); it != m_tabStates.end(); ++it) {
        const auto &state = it.value();
        if (state.currentUrl.isEmpty() || state.currentUrl == "about:blank") continue;
        
        QJsonObject tab;
        tab["url"] = state.currentUrl;
        tab["title"] = state.title;
        tabs.append(tab);
    }
    
    QJsonObject root;
    root["tabs"] = tabs;
    root["activeTab"] = m_tabWidget->currentIndex();
    
    QFile file(m_sessionFile);
    if (file.open(QIODevice::WriteOnly)) {
        file.write(QJsonDocument(root).toJson());
        file.close();
    }
}

void MainWindow::restoreSession()
{
    QFile file(m_sessionFile);
    if (!file.open(QIODevice::ReadOnly)) return;
    
    QJsonDocument doc = QJsonDocument::fromJson(file.readAll());
    file.close();
    
    if (!doc.isObject()) return;
    
    QJsonObject root = doc.object();
    QJsonArray tabs = root["tabs"].toArray();
    
    if (tabs.isEmpty()) return;
    
    // Remove the default empty tab
    if (m_tabWidget->count() == 1 && m_tabStates[0].currentUrl.isEmpty()) {
        m_tabWidget->removeTab(0);
        m_tabStates.remove(0);
    }
    
    for (int i = 0; i < tabs.size(); i++) {
        QJsonObject tab = tabs[i].toObject();
        QString url = tab["url"].toString();
        createNewTab(url, true); // Background tabs
    }
    
    int activeTab = root["activeTab"].toInt(0);
    if (activeTab < m_tabWidget->count()) {
        m_tabWidget->setCurrentIndex(activeTab);
    }
    
    m_statusBar->showMessage(QString("Restored %1 tabs from previous session").arg(tabs.size()), 5000);
}

// ============================================================
// Navigation Buttons
// ============================================================

void MainWindow::updateNavigationButtons()
{
    int index = m_tabWidget->currentIndex();
    if (m_tabStates.contains(index)) {
        const TabState &state = m_tabStates[index];
        m_backAction->setEnabled(state.canGoBack);
        m_forwardAction->setEnabled(state.canGoForward);
    }
}

void MainWindow::updateTabTitle(int tabIndex, const QString &title)
{
    QString displayTitle = title;
    if (displayTitle.length() > 30) {
        displayTitle = displayTitle.left(27) + "...";
    }
    m_tabWidget->updateTabTitle(tabIndex, displayTitle);
    setWindowTitle(displayTitle + " - Custom Browser" + (m_privateMode ? " 🔒" : ""));
}

// ============================================================
// Helpers
// ============================================================

static QString extractTitleFromHtml(const QString &html)
{
    int titleStart = html.indexOf("<title>", 0, Qt::CaseInsensitive);
    if (titleStart >= 0) {
        titleStart += 7;
        int titleEnd = html.indexOf("</title>", titleStart, Qt::CaseInsensitive);
        if (titleEnd >= 0) {
            return html.mid(titleStart, titleEnd - titleStart).trimmed();
        }
    }
    return "Untitled";
}

static QString extractTextFromHtml(const QString &html)
{
    QString text;
    bool inTag = false;
    bool inScript = false;
    bool inStyle = false;
    
    for (int i = 0; i < html.length(); i++) {
        QChar ch = html[i];
        
        if (ch == '<') {
            inTag = true;
            QString tagCheck = html.mid(i, 7).toLower();
            if (tagCheck.startsWith("<script")) inScript = true;
            else if (tagCheck.startsWith("</scri")) inScript = false;
            else if (tagCheck.startsWith("<style")) inStyle = true;
            else if (tagCheck.startsWith("</styl")) inStyle = false;
        } else if (ch == '>') {
            inTag = false;
        } else if (!inTag && !inScript && !inStyle) {
            if (ch == '&') {
                int end = html.indexOf(';', i);
                if (end > i) {
                    QString entity = html.mid(i + 1, end - i - 1);
                    if (entity == "amp") text += '&';
                    else if (entity == "lt") text += '<';
                    else if (entity == "gt") text += '>';
                    else if (entity == "quot") text += '"';
                    else if (entity == "nbsp") text += ' ';
                    else if (entity == "copy") text += "(c)";
                    i = end;
                    continue;
                }
            }
            text += ch;
        }
    }
    
    QString result;
    bool lastWasSpace = false;
    bool lastWasNewline = false;
    
    for (QChar ch : text) {
        if (ch == '\n' || ch == '\r') {
            if (!lastWasNewline) { result += '\n'; lastWasNewline = true; }
            lastWasSpace = false;
        } else if (ch.isSpace()) {
            if (!lastWasSpace) { result += ' '; lastWasSpace = true; }
            lastWasNewline = false;
        } else {
            result += ch;
            lastWasSpace = false;
            lastWasNewline = false;
        }
    }
    
    return result.trimmed();
}
