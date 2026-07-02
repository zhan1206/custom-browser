#include "download_manager.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QMessageBox>
#include <QDesktopServices>
#include <QUrl>
#include <QFileInfo>
#include <QDateTime>
#include <QDebug>

DownloadManager::DownloadManager(QWidget *parent)
    : QDialog(parent)
    , m_nextId(0)
{
    setWindowTitle("Downloads");
    resize(650, 400);
    setupUI();
}

void DownloadManager::setupUI()
{
    QVBoxLayout *layout = new QVBoxLayout(this);
    
    // Tree widget for download list
    m_treeWidget = new QTreeWidget();
    m_treeWidget->setHeaderLabels({"File", "Progress", "Size", "Speed", "Status"});
    m_treeWidget->setColumnWidth(0, 200);
    m_treeWidget->setColumnWidth(1, 150);
    m_treeWidget->setColumnWidth(2, 80);
    m_treeWidget->setColumnWidth(3, 80);
    m_treeWidget->setColumnWidth(4, 100);
    m_treeWidget->setAlternatingRowColors(true);
    m_treeWidget->setRootIsDecorated(false);
    layout->addWidget(m_treeWidget);
    
    // Action buttons
    QHBoxLayout *actions = new QHBoxLayout();
    
    m_pauseBtn = new QPushButton("Pause");
    connect(m_pauseBtn, &QPushButton::clicked, this, &DownloadManager::onPauseSelected);
    actions->addWidget(m_pauseBtn);
    
    m_resumeBtn = new QPushButton("Resume");
    connect(m_resumeBtn, &QPushButton::clicked, this, &DownloadManager::onResumeSelected);
    actions->addWidget(m_resumeBtn);
    
    m_cancelBtn = new QPushButton("Cancel");
    connect(m_cancelBtn, &QPushButton::clicked, this, &DownloadManager::onCancelSelected);
    actions->addWidget(m_cancelBtn);
    
    actions->addStretch();
    
    m_openBtn = new QPushButton("Open File");
    connect(m_openBtn, &QPushButton::clicked, this, &DownloadManager::onOpenFile);
    actions->addWidget(m_openBtn);
    
    m_clearBtn = new QPushButton("Clear Completed");
    connect(m_clearBtn, &QPushButton::clicked, this, &DownloadManager::onClearCompleted);
    actions->addWidget(m_clearBtn);
    
    QPushButton *closeBtn = new QPushButton("Close");
    connect(closeBtn, &QPushButton::clicked, this, &QDialog::accept);
    actions->addWidget(closeBtn);
    
    layout->addLayout(actions);
}

void DownloadManager::onDownloadStarted(const QString &url, const QString &filePath)
{
    int id = m_nextId++;
    
    QTreeWidgetItem *item = new QTreeWidgetItem();
    item->setText(0, QFileInfo(filePath).fileName());
    item->setText(2, "0 B");
    item->setText(3, "0 B/s");
    item->setText(4, "Starting...");
    item->setData(0, Qt::UserRole, id);
    item->setData(1, Qt::UserRole, filePath);
    item->setData(2, Qt::UserRole, url);
    
    // Progress bar
    QProgressBar *progressBar = new QProgressBar();
    progressBar->setRange(0, 100);
    progressBar->setValue(0);
    progressBar->setTextVisible(true);
    m_treeWidget->setItemWidget(item, 1, progressBar);
    
    m_treeWidget->addTopLevelItem(item);
    
    DownloadItem download;
    download.treeItem = item;
    download.progressBar = progressBar;
    download.url = url;
    download.filePath = filePath;
    download.bytesReceived = 0;
    download.totalBytes = 0;
    download.isPaused = false;
    download.isCompleted = false;
    download.startTime = QDateTime::currentSecsSinceEpoch();
    
    m_downloads[id] = download;
}

void DownloadManager::onDownloadProgress(qint64 received, qint64 total)
{
    // Find active download and update
    for (auto it = m_downloads.begin(); it != m_downloads.end(); ++it) {
        auto &dl = it.value();
        if (!dl.isCompleted && !dl.isPaused) {
            dl.bytesReceived = received;
            dl.totalBytes = total;
            
            // Update progress bar
            if (total > 0) {
                int percent = static_cast<int>((received * 100) / total);
                dl.progressBar->setValue(percent);
                dl.treeItem->setText(2, formatSize(total));
            }
            
            // Calculate speed
            qint64 elapsed = QDateTime::currentSecsSinceEpoch() - dl.startTime;
            qint64 speed = elapsed > 0 ? received / elapsed : 0;
            dl.treeItem->setText(3, formatSpeed(speed));
            
            // Update size
            dl.treeItem->setText(2, formatSize(received) + (total > 0 ? " / " + formatSize(total) : ""));
            
            // Status
            dl.treeItem->setText(4, "Downloading...");
            break;
        }
    }
}

void DownloadManager::onDownloadFinished(const QString &filePath)
{
    for (auto it = m_downloads.begin(); it != m_downloads.end(); ++it) {
        auto &dl = it.value();
        if (dl.filePath == filePath) {
            dl.isCompleted = true;
            dl.progressBar->setValue(100);
            dl.treeItem->setText(4, "Completed ✓");
            break;
        }
    }
}

void DownloadManager::onDownloadFailed(const QString &error)
{
    for (auto it = m_downloads.begin(); it != m_downloads.end(); ++it) {
        auto &dl = it.value();
        if (!dl.isCompleted) {
            dl.treeItem->setText(4, "Failed: " + error);
            dl.progressBar->setStyleSheet("QProgressBar::chunk { background: #c00; }");
            break;
        }
    }
}

void DownloadManager::onPauseSelected()
{
    QTreeWidgetItem *item = m_treeWidget->currentItem();
    if (!item) return;
    
    int id = item->data(0, Qt::UserRole).toInt();
    if (m_downloads.contains(id)) {
        m_downloads[id].isPaused = true;
        m_downloads[id].treeItem->setText(4, "Paused ⏸");
    }
}

void DownloadManager::onResumeSelected()
{
    QTreeWidgetItem *item = m_treeWidget->currentItem();
    if (!item) return;
    
    int id = item->data(0, Qt::UserRole).toInt();
    if (m_downloads.contains(id)) {
        m_downloads[id].isPaused = false;
        m_downloads[id].treeItem->setText(4, "Resuming...");
    }
}

void DownloadManager::onCancelSelected()
{
    QTreeWidgetItem *item = m_treeWidget->currentItem();
    if (!item) return;
    
    int id = item->data(0, Qt::UserRole).toInt();
    if (m_downloads.contains(id)) {
        m_downloads[id].treeItem->setText(4, "Cancelled ✕");
        m_downloads[id].isCompleted = true;
    }
}

void DownloadManager::onClearCompleted()
{
    QList<int> toRemove;
    for (auto it = m_downloads.begin(); it != m_downloads.end(); ++it) {
        if (it.value().isCompleted) {
            delete it.value().treeItem;
            toRemove.append(it.key());
        }
    }
    for (int id : toRemove) {
        m_downloads.remove(id);
    }
}

void DownloadManager::onOpenFile()
{
    QTreeWidgetItem *item = m_treeWidget->currentItem();
    if (!item) return;
    
    QString filePath = item->data(1, Qt::UserRole).toString();
    if (!filePath.isEmpty()) {
        QDesktopServices::openUrl(QUrl::fromLocalFile(filePath));
    }
}

QString DownloadManager::formatSpeed(qint64 bytesPerSec) const
{
    if (bytesPerSec < 1024) return QString("%1 B/s").arg(bytesPerSec);
    if (bytesPerSec < 1024 * 1024) return QString("%1 KB/s").arg(bytesPerSec / 1024.0, 0, 'f', 1);
    return QString("%1 MB/s").arg(bytesPerSec / (1024.0 * 1024.0), 0, 'f', 1);
}

QString DownloadManager::formatSize(qint64 bytes) const
{
    if (bytes < 1024) return QString("%1 B").arg(bytes);
    if (bytes < 1024 * 1024) return QString("%1 KB").arg(bytes / 1024.0, 0, 'f', 1);
    if (bytes < 1024 * 1024 * 1024) return QString("%1 MB").arg(bytes / (1024.0 * 1024.0), 0, 'f', 1);
    return QString("%1 GB").arg(bytes / (1024.0 * 1024.0 * 1024.0), 0, 'f', 2);
}

QString DownloadManager::formatTime(int seconds) const
{
    if (seconds < 60) return QString("%1s").arg(seconds);
    if (seconds < 3600) return QString("%1m %2s").arg(seconds / 60).arg(seconds % 60);
    return QString("%1h %2m").arg(seconds / 3600).arg((seconds % 3600) / 60);
}
