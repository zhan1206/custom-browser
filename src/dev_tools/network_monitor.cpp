#include "network_monitor.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QTreeWidget>
#include <QPushButton>
#include <QLabel>
#include <QHeaderView>

NetworkMonitor::NetworkMonitor(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle("Network Monitor");
    resize(750, 450);
    
    QVBoxLayout *layout = new QVBoxLayout(this);
    
    // Toolbar
    QHBoxLayout *toolbar = new QHBoxLayout();
    QPushButton *clearBtn = new QPushButton("Clear");
    toolbar->addWidget(clearBtn);
    QPushButton *filterBtn = new QPushButton("Filter...");
    toolbar->addWidget(filterBtn);
    toolbar->addStretch();
    QLabel *countLabel = new QLabel("0 requests");
    countLabel->setStyleSheet("color: #888;");
    toolbar->addWidget(countLabel);
    layout->addLayout(toolbar);
    
    // Request list
    QTreeWidget *requestList = new QTreeWidget();
    requestList->setHeaderLabels({"Method", "URL", "Status", "Type", "Size", "Time"});
    requestList->setColumnWidth(0, 60);
    requestList->setColumnWidth(1, 250);
    requestList->setColumnWidth(2, 60);
    requestList->setColumnWidth(3, 80);
    requestList->setColumnWidth(4, 70);
    requestList->setColumnWidth(5, 60);
    requestList->setAlternatingRowColors(true);
    requestList->setRootIsDecorated(false);
    layout->addWidget(requestList);
    
    QLabel *hintLabel = new QLabel("Network requests will appear here | Press F12 to toggle DevTools");
    hintLabel->setStyleSheet("color: #888; padding: 4px;");
    layout->addWidget(hintLabel);
}
