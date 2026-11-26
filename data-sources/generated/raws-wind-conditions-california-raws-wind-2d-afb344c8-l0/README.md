# RAWS Wind Conditions California — RAWS Wind 2D

WorldWideView Rust data-source package for `arcgis.afb344c84f5c.l0`.

ArcGIS FeatureServer layer 'RAWS Wind 2D' from 'RAWS Wind Conditions California'. Point-based RAWS station data showing wind conditions and related weather observations across California, refreshed frequently for fire weather monitoring.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afb344c84f5c441991126b6caa68cc04
- Service: https://services5.arcgis.com/bz1uwWPKUInZBK94/arcgis/rest/services/RAWS_Wind_2D_Public_View/FeatureServer
- Layer: `RAWS Wind 2D` (`esriGeometryPoint`)
- Owner: `ITS.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
