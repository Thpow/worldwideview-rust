# Monthly Precipitation — MonthPrecip

WorldWideView Rust data-source package for `arcgis.2f77b872dfee.l0`.

ArcGIS FeatureServer layer 'MonthPrecip' from 'Monthly Precipitation'. The average number of days per month with rainfall over 0.1” and 0.5” at various rain gauges is shown in this layer. This information is useful for budgeting for rainfall events that require Rain Event Action Plans or Monitoring. The data for this layer comes from NOAA daily rain gauges.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f77b872dfee455180fd5054b3fca28f
- Service: https://services3.arcgis.com/uYrPnJ33AoJIVlaW/arcgis/rest/services/Monthly_Precipitation/FeatureServer
- Layer: `MonthPrecip` (`esriGeometryPoint`)
- Owner: `ScottMeyer_OWP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
