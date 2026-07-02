#ifndef TAB_WIDGET_H
#define TAB_WIDGET_H

#include <QTabWidget>
#include <QPushButton>

/**
 * TabWidget - Browser tab bar
 * 
 * Manages browser tabs with close buttons.
 * Supports adding and removing tabs dynamically.
 */
class TabWidget : public QTabWidget
{
    Q_OBJECT

public:
    explicit TabWidget(QWidget *parent = nullptr);
    
    /// Add a new tab with a title
    int addNewTab(const QString &title = "New Tab");
    
    /// Update the title of a tab
    void updateTabTitle(int index, const QString &title);
    
    /// Set the content widget for a tab
    void setTabContent(int index, QWidget *content);
    
    /// Get the content widget for a tab
    QWidget *getTabContent(int index);

signals:
    /// Emitted when a tab's close button is clicked
    void tabCloseRequested(int index);

private:
    void setupTabCloseButton(int index);
};

#endif // TAB_WIDGET_H
