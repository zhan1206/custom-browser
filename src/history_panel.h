#ifndef HISTORY_PANEL_H
#define HISTORY_PANEL_H

#include <QDialog>
#include <QTreeWidget>
#include <QLineEdit>
#include <QComboBox>
#include <QPushButton>
#include <QDateEdit>

/**
 * HistoryPanel - Browsing history viewer
 * Supports: time-based filtering, search, delete, clear
 */
class HistoryPanel : public QDialog
{
    Q_OBJECT
public:
    explicit HistoryPanel(QWidget *parent = nullptr);

private slots:
    void onTimeRangeChanged(int index);
    void onSearch(const QString &text);
    void onDeleteSelected();
    void onClearAll();

private:
    void setupUI();
    void loadHistory();
    
    QTreeWidget *m_treeWidget;
    QLineEdit *m_searchEdit;
    QComboBox *m_timeRangeCombo;
    QPushButton *m_deleteBtn;
    QPushButton *m_clearAllBtn;
};

#endif // HISTORY_PANEL_H
