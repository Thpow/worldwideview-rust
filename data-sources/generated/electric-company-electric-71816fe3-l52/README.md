# Electric Company — Electric

WorldWideView Rust data-source package for `arcgis.71816fe3d352.l52`.

ArcGIS FeatureServer layer 'Electric' from 'Electric Company'. Shows the service area of each electric company in Wayne County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71816fe3d35245e8ba2099d6f586097c
- Service: https://services5.arcgis.com/q2nSlChj7QgGTANO/arcgis/rest/services/Electric_Company/FeatureServer
- Layer: `Electric` (`esriGeometryPolygon`)
- Owner: `WayneCountyNC-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
