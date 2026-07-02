#ifndef DOWNLOAD_MANAGER_H
#define DOWNLOAD_MANAGER_H

#include <QDialog>
#include <QTreeWidget>
#include <QPushButton>
#include <QProgressBar>
#include <QLabel>
#include <QMap>

/**
 * DownloadManager - Download management dialog
 * Supports: progress display, pause/resume/cancel, speed, ETA
 */
class DownloadManager : public QDialog
{
    Q_OBJECT
public:
    explicit DownloadManager(QWidget *parent = nullptr);

public slots:
    void onDownloadStarted(const QString &url, const QString &filePath);
    void onDownloadProgress(qint64 received, qint64 total);
    void onDownloadFinished(const QString &filePath);
    void onDownloadFailed(const QString &error);

private slots:
    void onPauseSelected();
    void onResumeSelected();
    void onCancelSelected();
    void onClearCompleted();
    void onOpenFile();

private:
    void setupUI();
    
    struct DownloadItem {
        QTreeWidgetItem *treeItem;
        QProgressBar *progressBar;
        QString url;
        QString filePath;
        qint64 bytesReceived;
        qint64 totalBytes;
        bool isPaused;
        bool isCompleted;
        qint64 startTime;
    };
    
    QTreeWidget *m_treeWidget;
    QPushButton *m_pauseBtn;
    QPushButton *m_resumeBtn;
    QPushButton *m_cancelBtn;
    QPushButton *m_clearBtn;
    QPushButton *m_openBtn;
    
    QMap<int, DownloadItem> m_downloads;
    int m_nextId;
    
    QString formatSpeed(qint64 bytesPerSec) const;
    QString formatSize(qint64 bytes) const;
    QString formatTime(int seconds) const;
};

#endif // DOWNLOAD_MANAGER_H
