# FEWS NET Admin 1

WorldWideView Rust data-source package for `arcgis.ec06adf30fab.l0`.

ArcGIS FeatureServer layer 'FEWS_NET_Admin_1' from 'FEWS NET Admin 1'. The layer contains the global admin 1 boundaries used by the Famine Early Warning Systems Network (FEWS NET). The administrative boundary files are gathered from various sources, including the Food and Agriculture Organization's Global Administrative Unit Layers (FAO-GAUL), Database of Global Administrative Areas (GADM), the Humanitarian Data Excha

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec06adf30fab443ba3812e81254e2a50
- Service: https://services.arcgis.com/4afxNopDcIy8LuPj/arcgis/rest/services/FEWS_NET_Admin_1/FeatureServer
- Layer: `FEWS_NET_Admin_1` (`esriGeometryPolygon`)
- Owner: `FEWS_NET`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
