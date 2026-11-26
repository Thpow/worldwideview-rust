# FEWS NET Admin2 — FEWS Admin2

WorldWideView Rust data-source package for `arcgis.f5eb4751570b.l0`.

ArcGIS FeatureServer layer 'FEWS_Admin2' from 'FEWS NET Admin2'. The layer contains the global admin 2 boundaries used by the Famine Early Warning Systems Network (FEWS NET). The administrative boundary files are gathered from various sources, including the Food and Agriculture Organization's Global Administrative Unit Layers (FAO-GAUL), Database of Global Administrative Areas (GADM), the Humanitarian Data Excha

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5eb4751570b4898998fd0f5e4da0fe7
- Service: https://services.arcgis.com/4afxNopDcIy8LuPj/arcgis/rest/services/FEWS_Admin2/FeatureServer
- Layer: `FEWS_Admin2` (`esriGeometryPolygon`)
- Owner: `FEWS_NET`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
