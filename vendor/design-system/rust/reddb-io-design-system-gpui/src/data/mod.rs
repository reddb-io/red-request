//! RedDB Data Kit components for structured data.

mod charts;
mod listing;
pub use listing::{Listing, ListingSchema, ListingSort, ListingDirection};
mod json_tree;
mod key_value_table;
mod kpi_card;
mod plot;
mod table;
mod summary_table;
pub use summary_table::{SummaryPriority, SummaryTable, SummaryTableSize};
mod table_explorer;
mod tree;

pub use crate::table::TableDividers;
pub use crate::{SeriesRole, Table, TableCell, TableError};
pub use charts::{
    BarCategory, BarChart, ChartCurve, ChartSize, Histogram, Sparkline, SparklineVariant,
    TimeSeries, TimeSeriesDataset, TimeSeriesPoint, TimeSeriesSize, TimeSeriesVariant, MonitorOptions, MonitorView, CountPlacement, LegendOverflow,
};
pub use json_tree::{JsonTree, JsonTreeError, JsonTreeEvent};
pub use key_value_table::{KeyValueRow, KeyValueTable, KeyValueTableSize};
pub use kpi_card::{KpiCard, KpiCardLayout, KpiCardSize, KpiPolarity, KpiTick};
pub use table::{
    DataColumn, DataTable, DataTableEdit, DataTableEvent, DataTableQuery, DataTableSize,
    SortDirection,
    TableActionItem, TableActionTone, TableBulkBarPosition,
};
pub use table_explorer::{ExplorerError, ExplorerRecord, TableExplorer};
pub use tree::{TreeNode, TreeView, TreeViewSize};

mod metric_strip;
pub use metric_strip::MetricStrip;

mod breakdown_bar;
pub use breakdown_bar::{BreakdownBar, BreakdownBarSize, BreakdownItem};

mod dashboard_filters;
pub use dashboard_filters::DashboardFilters;

mod dashboard_summary;
pub use dashboard_summary::{
    DashboardGroup, DashboardSummary, DashboardValue, dashboard_leader, summarize_dashboard,
};

mod dashboard_period;
pub use dashboard_period::{DashboardPeriod, DashboardPeriodFilter, HourCycle, PeriodPreset, PERIOD_PRESETS};

mod charts_dense;
mod charts_ext;
mod dashboard;
mod diagrams;
mod geometry;
mod explorers;
mod viewers;
mod metric_chart;
mod viz_frame;
mod viz_sync;

pub use charts_dense::{
    BulletChart, BulletItem, DumbbellChart, DumbbellItem, FlameGraph, FlameNode, FunnelChart,
    FunnelStage, HorizonChart, HorizonSeries, PercentileFan, PercentilePoint, SmallMultipleSeries,
    SmallMultiples, StateTimeline, StateTimelineRow, StateTimelineSegment,
};
pub use dashboard::{
    ChartColor, ChartColorPreset, DashboardFacet, DashboardFacetOption, DashboardGrid,
    DashboardGridSize, DashboardToolbar, DashboardToolbarSize, GaugeChart, GaugeChartSize,
};

pub use viz_frame::{
    CompactUnit, MinMaxAvgBucket, RingStream, TooltipPlacement, VizAnnotationTone,
    VizDensityProfile, VizDensityTier, VizEventAnnotation, VizFrame, VizFrameSurface,
    VizInteraction, VizLegendPlacement, VizMotionLevel, VizMotionPolicy, VizReferenceLine,
    VizScaleMode, VizState, VizThresholdBand, VizTooltip, VizTooltipRow, YAxisHysteresis,
    compute_tooltip_placement, downsample_minmax_avg, format_compact_number,
    solve_label_collisions, viz_motion_policy,
};
pub use viz_sync::{
    VizComparisonDelta, VizPinnedPoint, VizSyncAction, VizSyncGroup, VizSyncSnapshot, VizSyncState, VizSyncStore, compute_comparison_delta,
    viz_density_profile,
};

pub use charts_ext::{
    Candle, Candlestick, ChartSlice, CompositeChart, DonutChart, Gantt, GanttTask, GeoMap,
    Heatmap, MatrixHeatmap, PieChart, ProjectionChart, Quadrant, Radar, Sankey,
    Scatter, Treemap, Waterfall,
};
pub use metric_chart::{MetricAggregate, MetricChart, MetricChartSize, MetricChartVariant};
pub use diagrams::{
    Diagram, EntityRelationship, ExplodedLayers, Graph, IsometricBlock, IsometricScene,
    ObjectStack, PanZoomViewport, SceneViewport, SchemaDiagram, SequenceDiagram, WorkflowDiagram,
};
pub use explorers::{
    DeveloperPanel, DeveloperRequestInspector, DiffExplorer, EventSeriesExplorer, GraphExplorer,
    KeyValueExplorer, QueueExplorer, QueueView, RecordDiff, StatsExplorer, StatusBreakdown, StatusBreakdownSize,
    VectorExplorer,
};
pub use viewers::{
    ActivityTimeline, CodeField, DocumentViewer, EventLog, EventLogLayout, EventLogSize, EventLogTimePosition, HexViewer, LogEvent, StateGrid, TerminalSession,
    TraceWaterfall, VirtualList, XmlTree,
};
