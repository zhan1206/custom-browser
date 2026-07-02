#include "tab_widget.h"
#include <QTabBar>

TabWidget::TabWidget(QWidget *parent)
    : QTabWidget(parent)
{
    setTabsClosable(true);
    setMovable(true);
    setDocumentMode(true);
    setElideMode(Qt::ElideRight);
    
    setStyleSheet(
        "QTabWidget::pane {"
        "  border: 1px solid #ddd;"
        "  border-top: none;"
        "  background: white;"
        "}"
        "QTabBar::tab {"
        "  padding: 6px 12px;"
        "  border: 1px solid #ddd;"
        "  border-bottom: none;"
        "  background: #f0f0f0;"
        "  min-width: 100px;"
        "  max-width: 200px;"
        "}"
        "QTabBar::tab:selected {"
        "  background: white;"
        "  border-bottom: 2px solid #4A90D9;"
        "}"
        "QTabBar::tab:hover {"
        "  background: #e8e8e8;"
        "}"
        "QTabBar::close-button {"
        "  image: none;"
        "}"
    );
    
    connect(this, &QTabWidget::tabCloseRequested,
            this, &TabWidget::tabCloseRequested);
}

int TabWidget::addNewTab(const QString &title)
{
    int index = addTab(new QWidget(), title);
    setCurrentIndex(index);
    setupTabCloseButton(index);
    return index;
}

void TabWidget::updateTabTitle(int index, const QString &title)
{
    if (index >= 0 && index < count()) {
        setTabText(index, title);
    }
}

void TabWidget::setTabContent(int index, QWidget *content)
{
    if (index >= 0 && index < count()) {
        // Remove old widget
        QWidget *old = widget(index);
        if (old && old != content) {
            old->deleteLater();
        }
        
        // Set new content
        if (content) {
            // The tab already has the widget, just need to set it up
            // For now, the content widget is managed by the caller
        }
    }
}

QWidget *TabWidget::getTabContent(int index)
{
    if (index >= 0 && index < count()) {
        return widget(index);
    }
    return nullptr;
}

void TabWidget::setupTabCloseButton(int index)
{
    // Qt handles close buttons via setTabsClosable(true)
    // Additional customization can be added here
}
