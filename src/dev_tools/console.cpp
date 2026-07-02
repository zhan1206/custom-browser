#include "console.h"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QTextEdit>
#include <QLineEdit>
#include <QPushButton>
#include <QLabel>

Console::Console(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle("JavaScript Console");
    resize(600, 400);
    
    QVBoxLayout *layout = new QVBoxLayout(this);
    
    // Output area
    QTextEdit *outputArea = new QTextEdit();
    outputArea->setReadOnly(true);
    outputArea->setStyleSheet("background: #1e1e1e; color: #0f0; font-family: Consolas, monospace; font-size: 13px;");
    outputArea->setPlaceholderText("Console output will appear here...\n\n> JS engine integration pending.");
    layout->addWidget(outputArea);
    
    // Input area
    QHBoxLayout *inputLayout = new QHBoxLayout();
    QLineEdit *inputField = new QLineEdit();
    inputField->setPlaceholderText("Enter JavaScript expression...");
    inputField->setStyleSheet("font-family: Consolas, monospace; font-size: 13px;");
    inputLayout->addWidget(inputField);
    
    QPushButton *executeBtn = new QPushButton("Execute");
    inputLayout->addWidget(executeBtn);
    
    layout->addLayout(inputLayout);
    
    QLabel *hintLabel = new QLabel("Press F12 to toggle DevTools | Console logging will appear here");
    hintLabel->setStyleSheet("color: #888; padding: 4px;");
    layout->addWidget(hintLabel);
}
