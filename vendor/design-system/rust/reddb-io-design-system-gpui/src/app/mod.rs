//! RedDB Application Kit components for desktop workspaces.

mod application_workspace;
#[cfg(all(test, feature = "test-support"))]
mod collection_tests;
#[cfg(all(test, feature = "test-support"))]
mod frame_tests;
#[cfg(all(test, feature = "test-support"))]
mod list_row_tests;
mod sidebar;
mod settings;
pub use settings::{FilterCommand, FilterPlacement, FilterPanel, InspectorPanel, InspectorPanelSize, SettingsOverview, SettingsSection, SidebarDock};
mod split_view;
mod toolbar;
mod workspace_tabs;

pub use application_workspace::{
    ApplicationWorkspace, WorkspaceDocuments, WorkspaceFrame, cached_view, cached_view_with,
};
pub use sidebar::{
    SidebarPanel, SidebarPanelSize, SidebarRail, SidebarRailIndicator, SidebarRailItem, SidebarRailSize, SidebarSurface,
};
pub use split_view::SplitView;
pub use toolbar::{Toolbar, ToolbarAppearance, ToolbarItem};
pub use workspace_tabs::{WorkspaceTab, WorkspaceTabEvent, WorkspaceTabs, WorkspaceTabsSize};

mod command_palette;
mod commerce;
mod context_menu;
mod primitives;
mod shells;
mod workspace_views;

pub use command_palette::{CommandPalette, CommandPaletteCommand, CommandPaletteSize, OpenCommandPalette};
pub use commerce::{
    CategoryPreview, CheckoutForm, Incentive, OrderHistory, OrderSummary, ProductFeature,
    ProductList, ProductOverview, ProductQuickview, Review, ShoppingCart, StoreNavigation,
};
pub use context_menu::ContextMenu;
pub use primitives::{
    ActionPanel, CardHeading, ErrorBoundary, ListRow, ListRowSize, ListRowVariant, NodeBadge, NodeStatus, OutcomeScreen, PageHeading,
    PhaseSummary, Pill, SettingsRow, StatusBar, StatusBarItem, StatusBarSize, TelemetryRow,
    UsageMeter,
};
pub use shells::{
    ApplicationShell, BottomNavigation, Menubar, MultiColumnLayout, NavItem, PageFrame,
    PageFrameLayout, PlaybackControls, ShortcutHelp, SidebarLayout, SidebarNavigation, SidebarNavigationSize,
    SidebarNavigationItem, SpeedDial,
};
pub use workspace_views::{
    ActivityFeed, ActivityItem, ApprovalPrompt, CategoryFilter, ChangeReview, ChatMessage,
    ConfigPicker, ConfigPickerFooterPanel, ConfigPickerItem, ConfigPickerMetric,
    ConfigPickerMetricGroup, ConfigPickerSubOption, Diff, DiffLine, EntityInspector, EntityJourney,
    Filter, PromptComposer, PropertyPanel, TaskCard, TaskList, ToolActivity,
};
