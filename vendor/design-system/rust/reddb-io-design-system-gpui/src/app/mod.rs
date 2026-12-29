//! RedDB Application Kit components for desktop workspaces.

mod application_workspace;
#[cfg(all(test, feature = "test-support"))]
mod collection_tests;
#[cfg(all(test, feature = "test-support"))]
mod frame_tests;
#[cfg(all(test, feature = "test-support"))]
mod list_row_tests;
#[cfg(all(test, feature = "test-support"))]
mod usage_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod page_heading_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod outcome_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod entity_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod config_picker_tests;
#[cfg(test)]
mod pill_tests;
#[cfg(all(test, feature = "test-support"))]
mod dock_and_playback_tests;
#[cfg(all(test, feature = "test-support"))]
mod heading_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod shop_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod work_card_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod conversation_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod settings_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod menu_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod menu_tests;
#[cfg(all(test, feature = "test-support"))]
mod filter_panel_tests;
#[cfg(all(test, feature = "test-support"))]
mod sidebar_panel_tests;
#[cfg(all(test, feature = "test-support"))]
mod shortcut_help_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod diff_tests;
mod markers;
mod selection_glide;
mod sidebar_layout;
mod sidebar_panel;
mod sidebar_rail;
mod settings;
mod settings_row;
pub use settings::{InspectorPanel, InspectorPanelSize, SettingsOverview, SettingsSection};
pub use settings_row::SettingsRow;
mod split_view;
mod toolbar;
mod workspace_tabs;

pub use application_workspace::{
    ApplicationWorkspace, WorkspaceDocuments, WorkspaceFrame, cached_view, cached_view_with,
};
pub use sidebar_layout::{
    PrimaryNavigationItem, SidebarFootAlign, SidebarLayout, SidebarLayoutHeader, SidebarLayoutPanel, SidebarSide,
};
pub use sidebar_panel::{PanelSizing, SidebarPanel, SidebarPanelSize, SidebarSurface};
pub use sidebar_rail::{
    SidebarRail, SidebarRailIndicator, SidebarRailItem, SidebarRailSize, SidebarRailSizing,
};
pub use split_view::SplitView;
pub use toolbar::{Toolbar, ToolbarAppearance, ToolbarItem, ToolbarLabels, ToolbarOverflow};
pub use workspace_tabs::{WorkspaceTab, WorkspaceTabEvent, WorkspaceTabs, WorkspaceTabsSize};

mod activity_feed;
mod agent;
mod bottom_navigation;
mod category_filter;
mod change_review;
mod command_palette;
mod commerce;
mod cloud_resource_picker;
pub use cloud_resource_picker::{CloudResourcePicker, CloudResourceMode, CloudResourceAction, CloudResourceState};
mod cloud_database_picker;
pub use cloud_database_picker::{CloudAuthRealm, CloudDatabasePicker};
mod config_picker;
mod context_menu;
mod conversation;
mod diff;
mod entities;
mod filter;
mod filter_panel;
mod menubar;
mod nav_item;
mod operational;
mod orders;
mod outcomes;
mod panels;
mod primitives;
mod products;
mod shells;
mod shortcut_help;
mod speed_dial;
#[cfg(test)]
mod speed_dial_tests;
mod tasks;

pub use activity_feed::ActivityFeed;
pub use agent::{
    PromptComposer, PromptComposerSelector, PromptComposerStatus, ToolActivity, ToolStep, ToolStepStatus,
};
pub use bottom_navigation::{BottomNavigation, BottomNavigationItem};
pub use category_filter::{CategoryFilter, CategoryFilterOption};
pub use change_review::{ChangeReview, ReviewChange, ReviewState};
pub use command_palette::{CommandPalette, CommandPaletteCommand, CommandPaletteSize, OpenCommandPalette};
pub use commerce::{
    CheckoutField, CheckoutForm, CheckoutSection, Incentive, OrderSummary, OrderSummaryLine, ProductFeature,
    ProductFeatureMediaSide, ProductOverview, Review, StoreNavigation, StoreNavigationItem,
};
pub use context_menu::ContextMenu;
pub use conversation::{ApprovalDecision, ApprovalPrompt, ChatMessage, ChatMessageSpeaker, ChatMessageStatus};
pub use entities::{EntityInspector, EntityJourney, InspectorEntity, JourneyStage, JourneyState};
pub use filter::Filter;
pub use filter_panel::{FilterCriterion, FilterGroup, FilterPanel, FilterPlacement, FilterValues, SidebarMenu};
pub use menubar::{Menubar, MenubarMenu};
pub use nav_item::NavItem;
pub use operational::{GateState, PhaseGate, PhaseSummary, PlaybackControls};
pub use orders::{OrderHistory, OrderHistoryEntry, OrderHistoryLabels, ShoppingCart, ShoppingCartItem};
pub use outcomes::{ErrorBoundary, Outcome, OutcomeScreen};
pub use panels::{ActionPanel, PropertyPanel, TelemetryRow};
pub use primitives::{
    CardHeading, ListRow, ListRowSize, ListRowVariant, NodeBadge, NodeStatus, PageHeading,
    Pill, PillVariant, StatusBar, StatusBarItem, StatusBarSize,
    UsageMeter, UsageSegment,
};
pub use products::{CategoryPreview, ProductList, ProductListItem, ProductQuickview};
pub use shells::{
    ApplicationShell, MultiColumnLayout, PageFrame,
    PageFrameLayout, SidebarNavigation, SidebarNavigationSize,
    SidebarNavigationItem,
};
pub use speed_dial::{SpeedDial, SpeedDialAction};
pub use diff::{Diff, DiffMode, DiffRow};
pub use shortcut_help::{ShortcutCommand, ShortcutGroup, ShortcutHelp};
pub use tasks::{TaskCard, TaskList, TaskListItem, TaskState};
pub use config_picker::{
    ConfigPicker, ConfigPickerAccent, ConfigPickerFooterPanel, ConfigPickerItem, ConfigPickerMetric,
    ConfigPickerMetricGroup, ConfigPickerSubOption,
};
