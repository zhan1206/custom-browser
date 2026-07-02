#include "history_panel.h"
#include "ffi_bridge.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QMessageBox>
#include <QJsonDocument>
#include <QJsonArray>
#include <QJsonObject>
#include <QDebug>

HistoryPanel::HistoryPanel(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle("Browsing History");
    resize(750, 500);
    setupUI();
    loadHistory();
}

void HistoryPanel::setupUI()
{
    QVBoxLayout *layout = new QVBoxLayout(this);
    
    // Filter toolbar
    QHBoxLayout *filterLayout = new QHBoxLayout();
    
    m_searchEdit = new QLineEdit();
    m_searchEdit->setPlaceholderText("Search history...");
    m_searchEdit->setClearButtonEnabled(true);
    connect(m_searchEdit, &QLineEdit::textChanged, this, &HistoryPanel::onSearch);
    filterLayout->addWidget(m_searchEdit);
    
    m_timeRangeCombo = new QComboBox();
    m_timeRangeCombo->addItem("All Time", "all");
    m_timeRangeCombo->addItem("Today", "today");
    m_timeRangeCombo->addItem("Yesterday", "yesterday");
    m_timeRangeCombo->addItem("Last 7 Days", "7days");
    m_timeRangeCombo->addItem("Last 30 Days", "30days");
    connect(m_timeRangeCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            this, &HistoryPanel::onTimeRangeChanged);
    filterLayout->addWidget(m_timeRangeCombo);
    
    layout->addLayout(filterLayout);
    
    // Tree widget
    m_treeWidget = new QTreeWidget();
    m_treeWidget->setHeaderLabels({"Title", "URL", "Last Visited", "Visits"});
    m_treeWidget->setColumnWidth(0, 200);
    m_treeWidget->setColumnWidth(1, 300);
    m_treeWidget->setColumnWidth(2, 150);
    m_treeWidget->setColumnWidth(3, 60);
    m_treeWidget->setAlternatingRowColors(true);
    m_treeWidget->setSelectionMode(QAbstractItemView::ExtendedSelection);
    m_treeWidget->setSortingEnabled(true);
    connect(m_treeWidget, &QTreeWidget::itemDoubleClicked, this, [this](QTreeWidgetItem *item) {
        // Navigate to URL - handled by parent
        accept();
    });
    layout->addWidget(m_treeWidget);
    
    // Action buttons
    QHBoxLayout *actions = new QHBoxLayout();
    actions->addStretch();
    
    m_deleteBtn = new QPushButton("Delete Selected");
    connect(m_deleteBtn, &QPushButton::clicked, this, &HistoryPanel::onDeleteSelected);
    actions->addWidget(m_deleteBtn);
    
    m_clearAllBtn = new QPushButton("Clear All History");
    connect(m_clearAllBtn, &QPushButton::clicked, this, &HistoryPanel::onClearAll);
    actions->addWidget(m_clearAllBtn);
    
    QPushButton *closeBtn = new QPushButton("Close");
    connect(closeBtn, &QPushButton::clicked, this, &QDialog::accept);
    actions->addWidget(closeBtn);
    
    layout->addLayout(actions);
}

void HistoryPanel::loadHistory()
{
    m_treeWidget->clear();
    
    QString timeRange = m_timeRangeCombo->currentData().toString();
    // Get history from engine
    char *json = browser_engine_get_history(500);
    if (!json) return;
    
    QJsonDocument doc = QJsonDocument::fromJson(QByteArray(json));
    browser_engine_free_string(json);
    
    if (doc.isObject()) {
        QJsonArray entries = doc["entries"].toArray();
        for (const QJsonValue &val : entries) {
            QJsonObject obj = val.toObject();
            
            QTreeWidgetItem *item = new QTreeWidgetItem();
            item->setText(0, obj["title"].toString());
            item->setText(1, obj["url"].toString());
            
            // Format timestamp
            qint64 timestamp = obj["last_visited"].toVariant().toLongLong();
            QDateTime dt = QDateTime::fromSecsSinceEpoch(timestamp);
            item->setText(2, dt.toString("yyyy-MM-dd hh:mm"));
            
            item->setText(3, QString::number(obj["visit_count"].toInt()));
            
            m_treeWidget->addTopLevelItem(item);
        }
    }
    
    m_treeWidget->sortByColumn(2, Qt::DescendingOrder);
}

void HistoryPanel::onTimeRangeChanged(int /*index*/)
{
    loadHistory();
}

void HistoryPanel::onSearch(const QString &text)
{
    for (int i = 0; i < m_treeWidget->topLevelItemCount(); i++) {
        QTreeWidgetItem *item = m_treeWidget->topLevelItem(i);
        bool match = text.isEmpty() ||
            item->text(0).contains(text, Qt::CaseInsensitive) ||
            item->text(1).contains(text, Qt::CaseInsensitive);
        item->setHidden(!match);
    }
}

void HistoryPanel::onDeleteSelected()
{
    QList<QTreeWidgetItem*> selected = m_treeWidget->selectedItems();
    if (selected.isEmpty()) return;
    
    for (QTreeWidgetItem *item : selected) {
        delete item;
    }
}

void HistoryPanel::onClearAll()
{
    QMessageBox::StandardButton reply = QMessageBox::question(this, "Clear History",
        "Are you sure you want to clear all browsing history?",
        QMessageBox::Yes | QMessageBox::No);
    
    if (reply == QMessageBox::Yes) {
        browser_engine_clear_browsing_data();
        m_treeWidget->clear();
    }
}
