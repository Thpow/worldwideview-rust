# Traffic Signal Intersections

WorldWideView Rust data-source package for `arcgis.b35df51f5f27.l0`.

ArcGIS FeatureServer layer 'Signal_Intersections' from 'Traffic_Signal_Intersections'. Traffic signal intersections in the vicinity of the City of Centennial.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b35df51f5f274591941fb43115c6dc23
- Service: https://services2.arcgis.com/qzGaVFGfQxn25AYB/arcgis/rest/services/Traffic_Signal_Intersections/FeatureServer
- Layer: `Signal_Intersections` (`esriGeometryPoint`)
- Owner: `mdemmon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
