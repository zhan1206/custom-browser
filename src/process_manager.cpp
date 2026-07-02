#include "process_manager.h"
#include "ffi_bridge.h"
#include <QCoreApplication>
#include <QDir>
#include <QFileInfo>
#include <QDebug>
#include <QThread>

ProcessManager::ProcessManager(QObject *parent)
    : QObject(parent)
    , m_networkProcess(nullptr)
    , m_gpuProcess(nullptr)
    , m_healthCheckTimer(nullptr)
    , m_networkServiceAlive(false)
    , m_gpuProcessAlive(false)
{
    // Set up health check timer (every 5 seconds)
    m_healthCheckTimer = new QTimer(this);
    connect(m_healthCheckTimer, &QTimer::timeout, this, &ProcessManager::onHealthCheck);
}

ProcessManager::~ProcessManager()
{
    shutdownAll();
}

QString ProcessManager::findProcessExecutable(const QString &name) const
{
    // Look for the process executable relative to the main executable
    QString appDir = QCoreApplication::applicationDirPath();
    
    // Check in the same directory as the main app
    QStringList searchPaths = {
        appDir,
        appDir + "/processes",
        appDir + "/../processes/" + name,
        QDir::currentPath() + "/target/debug",
        QDir::currentPath() + "/target/release",
    };
    
    // Platform-specific executable extension
#ifdef Q_OS_WIN
    QString exeName = name + ".exe";
#else
    QString exeName = name;
#endif
    
    for (const QString &path : searchPaths) {
        QString fullPath = path + "/" + exeName;
        if (QFileInfo::exists(fullPath)) {
            return fullPath;
        }
    }
    
    // If not found, return the name itself (rely on PATH)
    return exeName;
}

QProcess *ProcessManager::createProcess(const QString &program, const QStringList &args)
{
    QProcess *process = new QProcess(this);
    process->setProcessChannelMode(QProcess::ForwardedChannels);
    
    qDebug() << "Starting process:" << program << args;
    process->start(program, args);
    
    if (!process->waitForStarted(5000)) {
        qWarning() << "Failed to start process:" << program 
                   << "Error:" << process->errorString();
        delete process;
        return nullptr;
    }
    
    qDebug() << "Process started: PID =" << process->processId();
    return process;
}

bool ProcessManager::startNetworkService()
{
    if (m_networkProcess && m_networkServiceAlive) {
        qDebug() << "Network service already running";
        return true;
    }
    
    QString exePath = findProcessExecutable("network-process");
    m_networkProcess = createProcess(exePath, {});
    
    if (m_networkProcess) {
        m_networkServiceAlive = true;
        connect(m_networkProcess, 
                QOverload<int, QProcess::ExitStatus>::of(&QProcess::finished),
                this, &ProcessManager::onNetworkProcessFinished);
        
        // Initialize IPC channel on Rust side
        qDebug() << "Network service started successfully";
    }
    
    return m_networkServiceAlive;
}

bool ProcessManager::startGPUProcess()
{
    if (m_gpuProcess && m_gpuProcessAlive) {
        qDebug() << "GPU process already running";
        return true;
    }
    
    QString exePath = findProcessExecutable("gpu-process");
    m_gpuProcess = createProcess(exePath, {});
    
    if (m_gpuProcess) {
        m_gpuProcessAlive = true;
        connect(m_gpuProcess,
                QOverload<int, QProcess::ExitStatus>::of(&QProcess::finished),
                this, &ProcessManager::onGPUProcessFinished);
        
        qDebug() << "GPU process started successfully";
    }
    
    return m_gpuProcessAlive;
}

qint64 ProcessManager::startRendererProcess(uint32_t tabId, const QString &url)
{
    // Check if renderer already exists for this tab
    if (m_rendererProcesses.contains(tabId)) {
        qDebug() << "Renderer already running for tab" << tabId;
        return m_rendererProcesses[tabId]->processId();
    }
    
    QString exePath = findProcessExecutable("renderer-process");
    QStringList args;
    args << QString::number(tabId);
    if (!url.isEmpty()) {
        args << url;
    }
    
    QProcess *process = createProcess(exePath, args);
    if (!process) {
        qWarning() << "Failed to start renderer for tab" << tabId;
        return -1;
    }
    
    m_rendererProcesses[tabId] = process;
    
    // Track process info
    ProcessInfo info;
    info.pid = process->processId();
    info.tabId = tabId;
    info.isAlive = true;
    m_rendererInfo[tabId] = info;
    
    // Connect crash handler
    connect(process, 
            QOverload<int, QProcess::ExitStatus>::of(&QProcess::finished),
            this, [this, tabId](int exitCode, QProcess::ExitStatus status) {
        onRendererProcessFinished(exitCode, status);
    });
    
    // Register with Rust engine
    browser_engine_start_renderer(tabId);
    
    qDebug() << "Renderer process started for tab" << tabId 
             << "PID:" << process->processId();
    
    return process->processId();
}

void ProcessManager::stopRendererProcess(uint32_t tabId)
{
    if (!m_rendererProcesses.contains(tabId)) {
        return;
    }
    
    QProcess *process = m_rendererProcesses[tabId];
    
    qDebug() << "Stopping renderer for tab" << tabId;
    
    // Try graceful shutdown first
    // Send shutdown message via IPC
    QJsonObject shutdownMsg;
    shutdownMsg["type"] = "Shutdown";
    QByteArray data = QJsonDocument(shutdownMsg).toJson();
    sendToRenderer(tabId, data);
    
    // Wait for graceful exit
    if (!process->waitForFinished(3000)) {
        // Force kill if not exited
        qDebug() << "Force killing renderer for tab" << tabId;
        process->kill();
        process->waitForFinished(2000);
    }
    
    // Cleanup
    browser_engine_stop_renderer(tabId);
    m_rendererProcesses.remove(tabId);
    m_rendererInfo.remove(tabId);
    delete process;
}

void ProcessManager::shutdownAll()
{
    qDebug() << "Shutting down all processes...";
    
    // Stop health checks
    if (m_healthCheckTimer) {
        m_healthCheckTimer->stop();
    }
    
    // Stop all renderers
    QList<uint32_t> tabIds = m_rendererProcesses.keys();
    for (uint32_t tabId : tabIds) {
        stopRendererProcess(tabId);
    }
    
    // Stop GPU process
    if (m_gpuProcess && m_gpuProcessAlive) {
        qDebug() << "Stopping GPU process...";
        m_gpuProcess->terminate();
        if (!m_gpuProcess->waitForFinished(5000)) {
            m_gpuProcess->kill();
        }
        m_gpuProcessAlive = false;
    }
    
    // Stop network service
    if (m_networkProcess && m_networkServiceAlive) {
        qDebug() << "Stopping network service...";
        m_networkProcess->terminate();
        if (!m_networkProcess->waitForFinished(5000)) {
            m_networkProcess->kill();
        }
        m_networkServiceAlive = false;
    }
    
    qDebug() << "All processes shut down";
}

bool ProcessManager::isRendererAlive(uint32_t tabId) const
{
    if (m_rendererInfo.contains(tabId)) {
        return m_rendererInfo[tabId].isAlive;
    }
    return false;
}

int ProcessManager::activeRendererCount() const
{
    return m_rendererProcesses.size();
}

void ProcessManager::sendToRenderer(uint32_t tabId, const QByteArray &data)
{
    if (data.isEmpty()) return;
    
    // Send via Rust FFI layer
    browser_engine_send_to_renderer(
        tabId,
        reinterpret_cast<const uint8_t*>(data.constData()),
        static_cast<size_t>(data.size())
    );
}

void ProcessManager::onRendererProcessFinished(int exitCode, QProcess::ExitStatus status)
{
    // Find which renderer crashed
    QProcess *process = qobject_cast<QProcess*>(sender());
    if (!process) return;
    
    uint32_t crashedTabId = 0;
    for (auto it = m_rendererProcesses.begin(); it != m_rendererProcesses.end(); ++it) {
        if (it.value() == process) {
            crashedTabId = it.key();
            break;
        }
    }
    
    if (status == QProcess::CrashExit) {
        qWarning() << "Renderer process for tab" << crashedTabId 
                   << "crashed! Exit code:" << exitCode;
        emit rendererCrashed(crashedTabId);
    } else {
        qDebug() << "Renderer process for tab" << crashedTabId 
                 << "exited normally. Code:" << exitCode;
    }
    
    // Update tracking
    if (m_rendererInfo.contains(crashedTabId)) {
        m_rendererInfo[crashedTabId].isAlive = false;
    }
    
    // Cleanup
    browser_engine_stop_renderer(crashedTabId);
    m_rendererProcesses.remove(crashedTabId);
}

void ProcessManager::onNetworkProcessFinished(int exitCode, QProcess::ExitStatus status)
{
    m_networkServiceAlive = false;
    
    if (status == QProcess::CrashExit) {
        qWarning() << "Network service crashed! Exit code:" << exitCode;
        emit networkServiceCrashed();
        
        // Auto-restart network service
        qDebug() << "Attempting to restart network service...";
        QThread::msleep(500);
        startNetworkService();
    } else {
        qDebug() << "Network service exited normally. Code:" << exitCode;
    }
}

void ProcessManager::onGPUProcessFinished(int exitCode, QProcess::ExitStatus status)
{
    m_gpuProcessAlive = false;
    
    if (status == QProcess::CrashExit) {
        qWarning() << "GPU process crashed! Exit code:" << exitCode;
        emit gpuProcessCrashed();
        
        // Auto-restart GPU process
        qDebug() << "Attempting to restart GPU process...";
        QThread::msleep(500);
        startGPUProcess();
    } else {
        qDebug() << "GPU process exited normally. Code:" << exitCode;
    }
}

void ProcessManager::onHealthCheck()
{
    // Check each renderer process
    for (auto it = m_rendererProcesses.begin(); it != m_rendererProcesses.end(); ++it) {
        QProcess *process = it.value();
        uint32_t tabId = it.key();
        
        if (process->state() == QProcess::NotRunning) {
            qWarning() << "Health check: Renderer for tab" << tabId << "is not running!";
            if (m_rendererInfo.contains(tabId)) {
                m_rendererInfo[tabId].isAlive = false;
            }
            emit rendererCrashed(tabId);
        }
    }
    
    // Check network service
    if (m_networkProcess && m_networkProcess->state() == QProcess::NotRunning) {
        qWarning() << "Health check: Network service is not running!";
        m_networkServiceAlive = false;
        emit networkServiceCrashed();
    }
    
    // Check GPU process
    if (m_gpuProcess && m_gpuProcess->state() == QProcess::NotRunning) {
        qWarning() << "Health check: GPU process is not running!";
        m_gpuProcessAlive = false;
        emit gpuProcessCrashed();
    }
    
    // Log status
    qDebug() << "Health check: Renderers:" << activeRendererCount()
             << "Network:" << m_networkServiceAlive
             << "GPU:" << m_gpuProcessAlive;
}
