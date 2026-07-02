# Custom Browser - User Guide

## Getting Started

### Launching the Browser

Double-click the Custom Browser icon, or run from terminal:

```bash
browser
browser --url https://example.com
browser --private
```

### First Launch

On first launch, you'll see a welcome tab. Enter a URL in the address bar to start browsing.

## Basic Navigation

| Action | Shortcut | Description |
|--------|----------|-------------|
| Enter URL | `Ctrl+L` | Focus the address bar |
| Go back | `Alt+←` | Return to previous page |
| Go forward | `Alt+→` | Go to next page |
| Refresh | `F5` | Reload current page |
| Force refresh | `Ctrl+F5` | Reload ignoring cache |
| Stop | `Esc` | Stop page loading |
| Home | | Go to home page |

## Tab Management

| Action | Shortcut |
|--------|----------|
| New tab | `Ctrl+T` |
| Close tab | `Ctrl+W` |
| Next tab | `Ctrl+Tab` |
| Previous tab | `Ctrl+Shift+Tab` |
| Reopen closed tab | `Ctrl+Shift+T` |

## Zoom

| Action | Shortcut |
|--------|----------|
| Zoom in | `Ctrl++` |
| Zoom out | `Ctrl+-` |
| Reset zoom | `Ctrl+0` |

## Bookmarks

| Action | Shortcut |
|--------|----------|
| Bookmark this page | `Ctrl+D` |
| Show all bookmarks | `Ctrl+Shift+O` |
| Toggle bookmark bar | `Ctrl+Shift+B` |

## History

| Action | Shortcut |
|--------|----------|
| Show history | `Ctrl+H` |
| Clear browsing data | `Ctrl+Shift+Delete` |

## Downloads

| Action | Shortcut |
|--------|----------|
| Show downloads | `Ctrl+J` |

## Find in Page

| Action | Shortcut |
|--------|----------|
| Find | `Ctrl+F` |
| Find next | `Enter` |
| Find previous | `Shift+Enter` |

## Developer Tools

| Action | Shortcut |
|--------|----------|
| Open DevTools | `F12` |
| Element Inspector | `Ctrl+Shift+I` |
| JavaScript Console | `Ctrl+Shift+J` |

## Private Browsing

To start a private browsing session:

- **GUI**: File > New Private Window
- **CLI**: `browser --private`

Private browsing mode:
- Does not save browsing history
- Does not store cookies after closing
- Does not save form data
- Uses a dark theme for visual distinction

## Settings

Access settings via Tools > Settings, or:

| Setting | Location |
|---------|----------|
| Home page | Settings > General |
| Search engine | Settings > General |
| Download path | Settings > General |
| Theme (Light/Dark/System) | Settings > Appearance |
| Tracker blocking | Settings > Privacy & Security |
| Clear browsing data | Settings > Data |

## Tips

1. **Search from address bar**: Type a search query directly (no need to go to a search engine)
2. **Drag tabs** to reorder them
3. **Middle-click** a link to open in background tab
4. **Right-click** for context menu options

## Troubleshooting

### Page won't load
- Check your internet connection
- Try force refresh (`Ctrl+F5`)
- Check if the URL is correct

### Browser is slow
- Close unused tabs
- Clear browsing data (Settings > Data)
- Check for resource-heavy pages

### Crashes
- The browser will automatically recover crashed tabs
- Report crashes via Help > About > Report Issue

## Feedback

- Report bugs: GitHub Issues
- Feature requests: GitHub Discussions
- Security issues: security@custombrowser.dev
