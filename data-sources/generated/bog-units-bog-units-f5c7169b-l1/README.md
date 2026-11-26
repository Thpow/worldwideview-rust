# BOG Units

WorldWideView Rust data-source package for `arcgis.f5c7169b0499.l1`.

ArcGIS FeatureServer layer 'BOG Units' from 'BOG Units'. Oil and Gas units in the state of Montana administered by the DNRC Board of Oil & Gas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5c7169b04994973b21f362d171ee011
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/BOG_Units/FeatureServer
- Layer: `BOG Units` (`esriGeometryPolygon`)
- Owner: `MontanaDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
