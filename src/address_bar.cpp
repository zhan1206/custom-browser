#include "address_bar.h"
#include <QKeyEvent>
#include <QFocusEvent>
#include <QAbstractItemView>
#include <QStringListModel>
#include <QUrl>

AddressBar::AddressBar(QWidget *parent)
    : QLineEdit(parent)
    , m_completer(nullptr)
    , m_searchEngineUrl("https://www.google.com/search?q=%s")
{
    setPlaceholderText("Search or enter URL...");
    setClearButtonEnabled(true);
    setStyleSheet(
        "QLineEdit {"
        "  padding: 6px 12px;"
        "  border: 1px solid #ccc;"
        "  border-radius: 16px;"
        "  background: #f5f5f5;"
        "  font-size: 14px;"
        "  min-width: 300px;"
        "}"
        "QLineEdit:focus {"
        "  border-color: #4A90D9;"
        "  background: white;"
        "}"
    );
    
    m_completer = new QCompleter(this);
    m_completer->setCaseSensitivity(Qt::CaseInsensitive);
    m_completer->setCompletionMode(QCompleter::PopupCompletion);
    m_completer->setMaxVisibleItems(10);
    setCompleter(m_completer);
}

void AddressBar::setSearchEngine(const QString &urlTemplate)
{
    m_searchEngineUrl = urlTemplate;
}

QString AddressBar::searchEngine() const
{
    return m_searchEngineUrl;
}

void AddressBar::addToHistory(const QString &url)
{
    if (!m_history.contains(url)) {
        m_history.prepend(url);
        if (m_history.size() > 100) {
            m_history.removeLast();
        }
        updateCompleter();
    }
}

void AddressBar::setBookmarkSuggestions(const QStringList &bookmarks)
{
    m_bookmarkUrls = bookmarks;
    updateCompleter();
}

bool AddressBar::isSearchQuery(const QString &text)
{
    // Check if it's a URL
    if (text.contains('.') && !text.contains(' ')) {
        return false; // Likely a URL
    }
    if (text.startsWith("http://") || text.startsWith("https://") ||
        text.startsWith("file://") || text == "about:blank") {
        return false; // Explicit URL
    }
    if (text.contains(' ') || !text.contains('.')) {
        return true; // Contains spaces = search query
    }
    return false;
}

void AddressBar::keyPressEvent(QKeyEvent *event)
{
    if (event->key() == Qt::Key_Return || event->key() == Qt::Key_Enter) {
        QString input = text().trimmed();
        if (!input.isEmpty()) {
            QString processed = processInput(input);
            
            // Add to history
            addToHistory(input);
            
            emit urlRequested(processed);
        }
        return;
    }
    
    if (event->key() == Qt::Key_Escape) {
        clearFocus();
        return;
    }
    
    QLineEdit::keyPressEvent(event);
}

void AddressBar::focusInEvent(QFocusEvent *event)
{
    QLineEdit::focusInEvent(event);
    selectAll();
}

void AddressBar::updateCompleter()
{
    // Combine history URLs and bookmark URLs for autocompletion
    QStringList allSuggestions;
    allSuggestions.append(m_history);
    
    // Add bookmark titles as suggestions
    for (const QString &url : m_bookmarkUrls) {
        if (!allSuggestions.contains(url)) {
            allSuggestions.append(url);
        }
    }
    
    QStringListModel *model = new QStringListModel(allSuggestions, m_completer);
    m_completer->setModel(model);
}

QString AddressBar::processInput(const QString &input) const
{
    QString trimmed = input.trimmed();
    
    // Already a full URL
    if (trimmed.startsWith("http://") || trimmed.startsWith("https://") ||
        trimmed.startsWith("file://") || trimmed == "about:blank") {
        return trimmed;
    }
    
    // Check if it's a URL-like input (contains dots, no spaces)
    if (trimmed.contains('.') && !trimmed.contains(' ')) {
        // Add http:// if no scheme
        if (!trimmed.contains("://")) {
            return "http://" + trimmed;
        }
        return trimmed;
    }
    
    // Treat as search query
    QString searchUrl = m_searchEngineUrl;
    searchUrl.replace("%s", QUrl::toPercentEncoding(trimmed));
    return searchUrl;
}
