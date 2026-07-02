#ifndef ADDRESS_BAR_H
#define ADDRESS_BAR_H

#include <QLineEdit>
#include <QCompleter>
#include <QStringList>

/**
 * AddressBar - URL input and search bar
 * 
 * Provides URL entry with autocompletion from history and bookmarks.
 * Supports search keyword detection and configurable search engine.
 */
class AddressBar : public QLineEdit
{
    Q_OBJECT

public:
    explicit AddressBar(QWidget *parent = nullptr);
    
    /// Set the search engine URL template (%s = query)
    void setSearchEngine(const QString &urlTemplate);
    
    /// Get the current search engine URL
    QString searchEngine() const;
    
    /// Add a URL to the history for autocompletion
    void addToHistory(const QString &url);
    
    /// Add bookmark URLs for autocompletion
    void setBookmarkSuggestions(const QStringList &bookmarks);
    
    /// Check if input is a search query (not a URL)
    static bool isSearchQuery(const QString &text);

signals:
    /// Emitted when the user requests navigation to a URL
    void urlRequested(const QString &url);
    
    /// Emitted when user types a search query
    void searchRequested(const QString &query);

protected:
    void keyPressEvent(QKeyEvent *event) override;
    void focusInEvent(QFocusEvent *event) override;

private:
    QCompleter *m_completer;
    QStringList m_history;
    QStringList m_bookmarkUrls;
    QString m_searchEngineUrl;
    
    void updateCompleter();
    QString processInput(const QString &input) const;
};

#endif // ADDRESS_BAR_H
