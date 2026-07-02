#include "bookmark_manager.h"
#include "ffi_bridge.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QInputDialog>
#include <QMessageBox>
#include <QFileDialog>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonArray>
#include <QDebug>

BookmarkManager::BookmarkManager(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle("Bookmark Manager");
    resize(700, 500);
    setupUI();
    loadBookmarks();
}

void BookmarkManager::setupUI()
{
    QVBoxLayout *layout = new QVBoxLayout(this);
    
    // Toolbar
    QHBoxLayout *toolbar = new QHBoxLayout();
    
    m_searchEdit = new QLineEdit();
    m_searchEdit->setPlaceholderText("Search bookmarks...");
    m_searchEdit->setClearButtonEnabled(true);
    connect(m_searchEdit, &QLineEdit::textChanged, this, &BookmarkManager::onSearch);
    toolbar->addWidget(m_searchEdit);
    
    toolbar->addStretch();
    
    m_addFolderBtn = new QPushButton("New Folder");
    connect(m_addFolderBtn, &QPushButton::clicked, this, &BookmarkManager::onAddFolder);
    toolbar->addWidget(m_addFolderBtn);
    
    m_importBtn = new QPushButton("Import");
    connect(m_importBtn, &QPushButton::clicked, this, &BookmarkManager::onImport);
    toolbar->addWidget(m_importBtn);
    
    m_exportBtn = new QPushButton("Export");
    connect(m_exportBtn, &QPushButton::clicked, this, &BookmarkManager::onExport);
    toolbar->addWidget(m_exportBtn);
    
    layout->addLayout(toolbar);
    
    // Tree widget
    m_treeWidget = new QTreeWidget();
    m_treeWidget->setHeaderLabels({"Title", "URL", "Folder"});
    m_treeWidget->setColumnWidth(0, 250);
    m_treeWidget->setColumnWidth(1, 300);
    m_treeWidget->setAlternatingRowColors(true);
    m_treeWidget->setSelectionMode(QAbstractItemView::ExtendedSelection);
    m_treeWidget->setSortingEnabled(true);
    connect(m_treeWidget, &QTreeWidget::itemDoubleClicked, this, &BookmarkManager::onOpenSelected);
    layout->addWidget(m_treeWidget);
    
    // Action buttons
    QHBoxLayout *actions = new QHBoxLayout();
    actions->addStretch();
    
    m_openBtn = new QPushButton("Open");
    connect(m_openBtn, &QPushButton::clicked, this, &BookmarkManager::onOpenSelected);
    actions->addWidget(m_openBtn);
    
    m_editBtn = new QPushButton("Edit");
    connect(m_editBtn, &QPushButton::clicked, this, &BookmarkManager::onEditSelected);
    actions->addWidget(m_editBtn);
    
    m_deleteBtn = new QPushButton("Delete");
    connect(m_deleteBtn, &QPushButton::clicked, this, &BookmarkManager::onDeleteSelected);
    actions->addWidget(m_deleteBtn);
    
    QPushButton *closeBtn = new QPushButton("Close");
    connect(closeBtn, &QPushButton::clicked, this, &QDialog::accept);
    actions->addWidget(closeBtn);
    
    layout->addLayout(actions);
}

void BookmarkManager::loadBookmarks()
{
    m_treeWidget->clear();
    
    char *json = browser_engine_get_bookmarks();
    if (!json) return;
    
    QJsonDocument doc = QJsonDocument::fromJson(QByteArray(json));
    browser_engine_free_string(json);
    
    if (doc.isArray()) {
        for (const QJsonValue &val : doc.array()) {
            QJsonObject obj = val.toObject();
            
            QTreeWidgetItem *item = new QTreeWidgetItem();
            item->setText(0, obj["title"].toString());
            item->setText(1, obj["url"].toString());
            item->setText(2, obj["folder"].toString());
            item->setData(0, Qt::UserRole, obj["id"].toInt());
            item->setData(1, Qt::UserRole, obj["url"].toString());
            
            m_treeWidget->addTopLevelItem(item);
        }
    }
}

void BookmarkManager::refreshBookmarkList()
{
    loadBookmarks();
}

void BookmarkManager::onAddFolder()
{
    bool ok;
    QString name = QInputDialog::getText(this, "New Folder", "Folder name:",
                                          QLineEdit::Normal, "", &ok);
    if (ok && !name.isEmpty()) {
        // Folder creation is handled by the Rust engine
        // browser_engine_create_bookmark_folder(name.toUtf8().constData());
        refreshBookmarkList();
    }
}

void BookmarkManager::onDeleteSelected()
{
    QList<QTreeWidgetItem*> selected = m_treeWidget->selectedItems();
    if (selected.isEmpty()) return;
    
    QMessageBox::StandardButton reply = QMessageBox::question(this, "Delete",
        QString("Delete %1 bookmark(s)?").arg(selected.size()),
        QMessageBox::Yes | QMessageBox::No);
    
    if (reply == QMessageBox::Yes) {
        for (QTreeWidgetItem *item : selected) {
            delete item;
        }
    }
}

void BookmarkManager::onEditSelected()
{
    QList<QTreeWidgetItem*> selected = m_treeWidget->selectedItems();
    if (selected.isEmpty()) return;
    
    QTreeWidgetItem *item = selected.first();
    QString currentTitle = item->text(0);
    QString currentUrl = item->text(1);
    
    bool ok;
    QString newTitle = QInputDialog::getText(this, "Edit Bookmark", "Title:",
                                              QLineEdit::Normal, currentTitle, &ok);
    if (ok) {
        item->setText(0, newTitle);
    }
}

void BookmarkManager::onOpenSelected()
{
    QList<QTreeWidgetItem*> selected = m_treeWidget->selectedItems();
    if (selected.isEmpty()) return;
    
    QString url = selected.first()->text(1);
    if (!url.isEmpty()) {
        // Emit signal or navigate
        accept();
        // The parent window should handle navigation
    }
}

void BookmarkManager::onSearch(const QString &text)
{
    for (int i = 0; i < m_treeWidget->topLevelItemCount(); i++) {
        QTreeWidgetItem *item = m_treeWidget->topLevelItem(i);
        bool match = text.isEmpty() ||
            item->text(0).contains(text, Qt::CaseInsensitive) ||
            item->text(1).contains(text, Qt::CaseInsensitive);
        item->setHidden(!match);
    }
}

void BookmarkManager::onImport()
{
    QString filePath = QFileDialog::getOpenFileName(this, "Import Bookmarks",
        QString(), "HTML Files (*.html);;JSON Files (*.json);;All Files (*)");
    if (!filePath.isEmpty()) {
        // TODO: Implement bookmark import
        QMessageBox::information(this, "Import", "Bookmark import will be available in a future update.");
    }
}

void BookmarkManager::onExport()
{
    QString filePath = QFileDialog::getSaveFileName(this, "Export Bookmarks",
        "bookmarks.json", "JSON Files (*.json)");
    if (!filePath.isEmpty()) {
        char *json = browser_engine_get_bookmarks();
        if (json) {
            QFile file(filePath);
            if (file.open(QIODevice::WriteOnly)) {
                file.write(json);
                file.close();
                QMessageBox::information(this, "Export", "Bookmarks exported successfully.");
            }
            browser_engine_free_string(json);
        }
    }
}
