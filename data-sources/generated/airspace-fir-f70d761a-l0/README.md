# Airspace — FIR

WorldWideView Rust data-source package for `arcgis.f70d761a8665.l0`.

ArcGIS FeatureServer layer 'FIR' from 'Airspace'. Airspaces within the Dutch FIR.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f70d761a86654aea8a7f1764c83d183a
- Service: https://services-eu1.arcgis.com/OtUwzhpKSdeXgRIB/arcgis/rest/services/Airspaces_data/FeatureServer
- Layer: `FIR` (`esriGeometryPolygon`)
- Owner: `LVNL_algemeen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
