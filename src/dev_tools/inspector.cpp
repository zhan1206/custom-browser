#include "inspector.h"
#include <QVBoxLayout>
#include <QSplitter>
#include <QTreeWidget>
#include <QTextEdit>
#include <QLabel>

Inspector::Inspector(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle("Element Inspector");
    resize(600, 500);
    
    QVBoxLayout *layout = new QVBoxLayout(this);
    
    QSplitter *splitter = new QSplitter(Qt::Vertical);
    
    // DOM tree view
    QTreeWidget *domTree = new QTreeWidget();
    domTree->setHeaderLabels({"Element", "Attributes"});
    domTree->setAlternatingRowColors(true);
    splitter->addWidget(domTree);
    
    // Style panel
    QTextEdit *stylePanel = new QTextEdit();
    stylePanel->setReadOnly(true);
    stylePanel->setPlaceholderText("Select an element to view its styles...");
    splitter->addWidget(stylePanel);
    
    splitter->setStretchFactor(0, 2);
    splitter->setStretchFactor(1, 1);
    
    layout->addWidget(splitter);
    
    QLabel *hintLabel = new QLabel("Right-click on page content → Inspect Element to use this tool");
    hintLabel->setStyleSheet("color: #888; padding: 4px;");
    layout->addWidget(hintLabel);
}
