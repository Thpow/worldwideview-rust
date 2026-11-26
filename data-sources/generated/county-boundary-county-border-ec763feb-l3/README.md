# County Boundary — County Border

WorldWideView Rust data-source package for `arcgis.ec763febd895.l3`.

ArcGIS FeatureServer layer 'County Border' from 'County Boundary'. Web layer showing the Wayne County boundary

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec763febd895444e8495b6db5ff34f69
- Service: https://services5.arcgis.com/q2nSlChj7QgGTANO/arcgis/rest/services/County_Boundary/FeatureServer
- Layer: `County Border` (`esriGeometryPolygon`)
- Owner: `WayneCountyNC-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
