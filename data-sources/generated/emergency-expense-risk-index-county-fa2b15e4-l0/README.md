# Emergency Expense Risk Index — County

WorldWideView Rust data-source package for `arcgis.fa2b15e47d1d.l0`.

ArcGIS FeatureServer layer 'County' from 'Emergency Expense Risk Index'. This layer shows the risk that households within an area would not be able to afford a $400 emergency expense. This is shown by county, tract, and block group.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa2b15e47d1d404eba16a8436ec97ce0
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Emergency_Expense_Risk/FeatureServer
- Layer: `County` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
