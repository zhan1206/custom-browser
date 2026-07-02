#ifndef PROCESS_MANAGER_H
#define PROCESS_MANAGER_H

#include <QObject>
#include <QProcess>
#include <QMap>
#include <QTimer>
#include <QString>

/**
 * ProcessManager - Manages browser child processes
 * 
 * Handles:
 * - Starting renderer processes per tab
 * - Starting network service process
 * - Starting GPU process
 * - Monitoring process health (crash detection)
 * - Graceful shutdown
 * - Process crash recovery
 */
class ProcessManager : public QObject
{
    Q_OBJECT

public:
    explicit ProcessManager(QObject *parent = nullptr);
    ~ProcessManager();

    /// Start the network service process
    bool startNetworkService();
    
    /// Start the GPU process
    bool startGPUProcess();
    
    /// Start a renderer process for a tab
    /// Returns the process ID on success, -1 on failure
    qint64 startRendererProcess(uint32_t tabId, const QString &url = QString());
    
    /// Stop a specific renderer process
    void stopRendererProcess(uint32_t tabId);
    
    /// Stop all processes gracefully
    void shutdownAll();
    
    /// Check if a process is still running
    bool isRendererAlive(uint32_t tabId) const;
    
    /// Get the number of active renderer processes
    int activeRendererCount() const;
    
    /// Send a message to a renderer process
    void sendToRenderer(uint32_t tabId, const QByteArray &data);

signals:
    /// Emitted when a renderer process crashes
    void rendererCrashed(uint32_t tabId);
    
    /// Emitted when network service crashes
    void networkServiceCrashed();
    
    /// Emitted when GPU process crashes
    void gpuProcessCrashed();
    
    /// Emitted when all processes are ready
    void allProcessesReady();

private slots:
    void onRendererProcessFinished(int exitCode, QProcess::ExitStatus status);
    void onNetworkProcessFinished(int exitCode, QProcess::ExitStatus status);
    void onGPUProcessFinished(int exitCode, QProcess::ExitStatus status);
    void onHealthCheck();

private:
    QProcess *createProcess(const QString &program, const QStringList &args);
    void setupProcessMonitoring(QProcess *process);
    QString findProcessExecutable(const QString &name) const;
    
    // Process instances
    QProcess *m_networkProcess;
    QProcess *m_gpuProcess;
    QMap<uint32_t, QProcess*> m_rendererProcesses;
    
    // Health check timer
    QTimer *m_healthCheckTimer;
    
    // Process tracking
    struct ProcessInfo {
        qint64 pid;
        uint32_t tabId;
        bool isAlive;
    };
    QMap<uint32_t, ProcessInfo> m_rendererInfo;
    
    bool m_networkServiceAlive;
    bool m_gpuProcessAlive;
};

#endif // PROCESS_MANAGER_H
