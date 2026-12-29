//! RedDB Data Kit components for structured data.

mod bar_chart;
mod candlestick;
mod chart_paint;
mod charts;
mod composite_chart;
#[cfg(test)]
mod composite_chart_tests;
mod composite_model;
mod composite_squares;
mod listing;
pub use listing::{Listing, ListingSchema, ListingSort, ListingDirection};
mod json_tree;
mod key_value_table;
mod kpi_card;
mod plot;
mod projection_chart;
mod radar;
mod round_times;
mod sankey;
mod sankey_layout;
mod scatter;
mod scene;
mod sparkline;
mod table;
mod table_edit;
mod table_menu;
mod table_rows;
mod table_selection;
mod table_tools;
pub use table_edit::TableChange;
pub(crate) use table_edit::CellEditor;
pub(crate) use table_menu::corner;
pub use table_rows::TableActionsReveal;
pub use table_tools::{TableFacet, TableFacetOption};
pub(crate) use table_tools::{Tool, count_badge};
pub use table_selection::{DataTableSelection, TableBulkFailure};
mod summary_table;
pub use summary_table::{SummaryPriority, SummaryTable, SummaryTableSize};
mod table_explorer;
#[cfg(test)]
mod table_explorer_tests;
#[cfg(test)]
mod hex_viewer_tests;
mod tree;

pub use crate::table::TableDividers;
pub use crate::{SeriesRole, Table, TableCell, TableError};
pub use bar_chart::{BarCategory, BarChart, BarChartSize, BarSeries, BarSort};
pub use composite_chart::{
    CandlePoint, ChartLayout, ChartReadout, CompositeAxis, CompositeChart, CompositeChartSize, CompositeColumnMode,
    CompositeDash, CompositePoint, CompositeReference, CompositeSeries, CompositeX,
};
pub use charts::{
    ChartCurve, ChartSize, Histogram, HistogramSize, Sparkline, SparklineSize, SparklineVariant,
    TimeSeries, TimeSeriesDataset, TimeSeriesPoint, TimeSeriesSize, TimeSeriesVariant, MonitorOptions, MonitorView, CountPlacement, LegendOverflow,
};
pub use json_tree::{JsonTree, JsonTreeError, JsonTreeEvent, JsonTreeSize};
pub use key_value_table::{KeyValueRow, KeyValueTable, KeyValueTableSize};
pub use kpi_card::{KpiCard, KpiCardLayout, KpiCardSize, KpiCardTone, KpiCardVariant, KpiPolarity, KpiTick};
pub use table::{
    DataColumn, DataTable, DataTableChange, DataTableEdit, DataTableEvent, DataTableQuery, DataTableSize,
    SortDirection,
    TableActionItem, TableActionTone, TableBulkBarPosition,
};
pub use table_explorer::{
    ExplorerError, ExplorerRecord, TableExplorer, TableExplorerEvent, TableExplorerSize,
};
pub use tree::{TreeNode, TreeReorder, TreeReorderPosition, TreeView, TreeViewSize};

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
pub use dashboard_period::{DashboardPeriod, DashboardPeriodFilter, DashboardPeriodFilterSize, HourCycle, PeriodPreset, PERIOD_PRESETS};

mod chart_actions;
mod chart_scale;
mod charts_dense;
mod circular;
mod heatmap;
pub use heatmap::{Heatmap, HeatmapPoint, HeatmapSize};
mod dashboard;
mod dashboard_grid;
#[cfg(test)]
mod dashboard_grid_tests;
mod dense_frame;
mod diagram;
mod dumbbell;
mod flame_graph;
mod funnel;
mod horizon;
mod percentile_fan;
mod small_multiples;
mod geometry;
mod exploded_layers;
mod geo_map;
mod isometric;
mod interval_plot;
mod mark_list;
mod matrix_heatmap;
mod over_page;
mod pan_zoom;
mod scene_viewport;
mod treemap;
mod waterfall;
mod workflow_diagram;
mod activity_timeline;
mod code_field;
mod developer_panel;
#[cfg(all(test, feature = "test-support"))]
mod developer_size_tests;
mod diff_explorer;
mod document_viewer;
mod event_series_explorer;
mod explorer;
#[cfg(all(test, feature = "test-support"))]
mod explorer_size_tests;
mod graph;
mod graph_communities;
mod graph_explorer;
mod graph_model;
mod explorers;
mod key_value_explorer;
mod queue_explorer;
mod queue_view;
mod record_diff;
#[cfg(all(test, feature = "test-support"))]
mod record_diff_tests;
mod request_inspector;
mod stats_explorer;
mod terminal_session;
#[cfg(all(test, feature = "test-support"))]
mod tool_size_tests;
#[cfg(all(test, feature = "test-support"))]
mod tree_tests;
mod vector_explorer;
mod xml_tree;
#[cfg(all(test, feature = "test-support"))]
mod viewer_size_tests;
mod viewers;
mod metric_chart;
mod schema_plot;
mod sequence_diagram;
mod visualization;
#[cfg(test)]
mod visualization_tests;
mod room;
mod viz_frame;
#[cfg(test)]
mod viz_frame_tests;
mod viz_sync;

pub use charts_dense::{
    BulletChart, BulletChartSize, BulletItem, StateTimeline, StateTimelineRow, StateTimelineSegment, StateTimelineSize,
};
pub use dense_frame::DenseChartSize;
pub use dumbbell::{DumbbellChart, DumbbellItem};
pub use flame_graph::{FlameGraph, FlameNode};
pub use funnel::{FunnelChart, FunnelStage};
pub use horizon::{HorizonChart, HorizonSeries};
pub use percentile_fan::{PercentileFan, PercentilePoint};
pub use small_multiples::{SmallMultipleSeries, SmallMultiples};
pub use dashboard::{
    ChartColor, DashboardFacet, DashboardFacetOption, DashboardToolbar, DashboardToolbarSize, GaugeChart, GaugeChartSize,
};
pub use dashboard_grid::{ChartColorPreset, DashboardColumns, DashboardGrid, DashboardGridSize, DashboardTile};

pub use viz_frame::{
    CompactUnit, MinMaxAvgBucket, RingStream, TooltipPlacement, VizAnnotationTone,
    VizDensityProfile, VizDensityTier, VizEventAnnotation, VizFrame, VizFrameSize, VizFrameSurface,
    VizInteraction, VizLegendPlacement, VizMotionLevel, VizMotionPolicy, VizReferenceLine,
    VizScaleMode, VizState, VizTableRow, VizThresholdBand, VizTooltip, VizTooltipRow, YAxisHysteresis,
    compute_tooltip_placement, downsample_minmax_avg, format_compact_number,
    solve_label_collisions, viz_motion_policy, viz_table_columns, viz_table_csv,
};
pub use viz_sync::{
    VizComparisonDelta, VizPinnedPoint, VizSyncAction, VizSyncGroup, VizSyncSnapshot, VizSyncState, VizSyncStore, compute_comparison_delta,
    viz_density_profile,
};

pub use interval_plot::{Gantt, ScheduleMarker, ScheduleWindow, TimeInterval, TraceWaterfall};
pub use matrix_heatmap::{MatrixAxis, MatrixCell, MatrixHeatmap};
pub use treemap::{Treemap, TreemapNode};
pub use waterfall::{Waterfall, WaterfallStep};
pub use candlestick::Candlestick;
pub use projection_chart::{ProjectionChart, ProjectionPoint};
pub use radar::{Radar, RadarAxis, RadarSeries};
pub use sankey::{Sankey, SankeyLink, SankeyNode};
pub use scatter::{Quadrant, QuadrantPoint, Scatter, ScatterGoal, ScatterPoint, ScatterRegion, ScatterScale};
pub use visualization::VisualizationSize;
pub use circular::{ChartSlice, CircularChartSize, DonutChart, PieChart};
pub use metric_chart::{MetricAggregate, MetricChart, MetricChartSize, MetricChartVariant};
pub use diagram::{Diagram, DiagramDirection, DiagramEdge, DiagramNode, DiagramNodeKind};
pub use graph::{Graph, GraphAction, GraphInteraction, GraphPart};
pub use graph_explorer::{GraphEmptyReason, GraphExplorer, GraphQuery};
pub use graph_model::{GraphColor, GraphData, GraphEdge, GraphNode};
pub use exploded_layers::{ExplodedLayer, ExplodedLayers};
pub use geo_map::{GeoMap, GeoMapPoint, GeoMapPolygon, GeoMapRegion, GeoMapRoute};
pub use isometric::{IsometricBlock, IsometricItem, IsometricScene, ObjectStack};
pub use pan_zoom::{PanZoomControls, PanZoomView, PanZoomViewport, SceneBounds};
pub use scene_viewport::{SceneAnnotation, SceneFollowReason, SceneViewport};
pub use workflow_diagram::{
    WorkflowData, WorkflowDiagram, WorkflowEdge, WorkflowNode, WorkflowPort, WorkflowSide,
};
pub use schema_plot::{
    EntityRelationship, SchemaDelete, SchemaDiagram, SchemaEntity, SchemaEntityKind, SchemaField, SchemaRelation,
};
pub use sequence_diagram::{SequenceDiagram, SequenceMessage, SequenceMessageKind, SequenceParticipant};
pub use explorers::{StatusBreakdown, StatusBreakdownSize};
pub use record_diff::{RecordDiff, RecordDiffMode};
pub use activity_timeline::{ActivityTimeline, ActivityTimelineEvent, ActivityTimelineRow};
pub use code_field::{CodeField, CodeFieldCompletion, CodeFieldGrammar, CodeFieldSuggestion, CodeFieldToken, VariableGrammar};
pub use developer_panel::DeveloperPanel;
pub use diff_explorer::{DiffExplorer, DiffExplorerEntry};
pub use document_viewer::{DocumentMode, DocumentPresentation, DocumentSelection, DocumentViewer};
pub use event_series_explorer::{EventPoint, EventSeries, EventSeriesExplorer};
pub use key_value_explorer::{KeyValueExplorer, KvEntry};
pub use queue_explorer::{QueueCommand, QueueEvent, QueueExplorer, QueueMessage};
pub use request_inspector::{DeveloperRequest, DeveloperRequestInspector, RequestPhase};
pub use queue_view::{QueueSlot, QueueView};
pub use stats_explorer::{StatsExplorer, StatsMetric};
pub use terminal_session::{TerminalInteraction, TerminalModes, TerminalPhase, TerminalScreen, TerminalSession};
pub use vector_explorer::{VectorExplorer, VectorQuery, VectorRow, VectorSearchRequest, VectorSearchResponse};
pub use xml_tree::{XmlTree, XmlTreeError, XmlTreeEvent};
pub use viewers::{
    EventLog, EventLogLayout, EventLogSize, EventLogTimePosition, HexViewer, HexViewerSize, LogEvent, StateCell, StateGrid, StateGridSize,
    VirtualList, VirtualListSize, VirtualListUnit,
};
