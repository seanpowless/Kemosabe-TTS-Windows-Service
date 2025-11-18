// Background service worker for HandySTT extension
// Currently minimal - can be extended for:
// - Keyboard shortcuts
// - Context menu integration
// - Badge updates based on service status

console.log('HandySTT background service worker loaded');

// Optional: Add context menu for transcription
chrome.runtime.onInstalled.addListener(() => {
  console.log('HandySTT extension installed');
});

// Optional: Listen for keyboard shortcuts
// chrome.commands.onCommand.addListener((command) => {
//   if (command === 'start-recording') {
//     // Trigger recording
//   }
// });
