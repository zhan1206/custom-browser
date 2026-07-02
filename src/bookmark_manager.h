#ifndef BOOKMARK_MANAGER_H
#define BOOKMARK_MANAGER_H

#include <QDialog>
#include <QTreeWidget>
#include <QPushButton>
#include <QLineEdit>

/**
 * BookmarkManager - Bookmark management dialog
 * Supports: add, edit, delete, folder management, search
 */
class BookmarkManager : public QDialog
{
    Q_OBJECT
public:
    explicit BookmarkManager(QWidget *parent = nullptr);

private slots:
    void onAddFolder();
    void onDeleteSelected();
    void onEditSelected();
    void onOpenSelected();
    void onSearch(const QString &text);
    void onImport();
    void onExport();

private:
    void setupUI();
    void refreshBookmarkList();
    void loadBookmarks();
    
    QTreeWidget *m_treeWidget;
    QLineEdit *m_searchEdit;
    QPushButton *m_addFolderBtn;
    QPushButton *m_deleteBtn;
    QPushButton *m_editBtn;
    QPushButton *m_openBtn;
    QPushButton *m_importBtn;
    QPushButton *m_exportBtn;
};

#endif // BOOKMARK_MANAGER_H
