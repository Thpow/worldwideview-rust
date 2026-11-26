# Tropical Spaghetti Plots (N. America) — Points

WorldWideView Rust data-source package for `arcgis.97fafff0dbc6.l1`.

ArcGIS FeatureServer layer 'Points' from 'Tropical Spaghetti Plots (N. America)'. The forecast model and model consensus tracks for an active tropical cyclone, with points along their path indicating the valid time.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=97fafff0dbc642e29429d931b456a96d
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/Spaghetti_Plots/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `jeffhuffman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
