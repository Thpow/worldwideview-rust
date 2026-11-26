# Roads: Forest City Roads

WorldWideView Rust data-source package for `arcgis.0321ac7a4923.l6`.

ArcGIS FeatureServer layer 'Forest City Roads' from 'Roads'. Susquehanna County Roads

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0321ac7a4923429d9f4d147c4602416b
- Service: https://services5.arcgis.com/lmuC4NmaSm4GH9h5/arcgis/rest/services/Roads/FeatureServer
- Layer: `Forest City Roads` (`esriGeometryPolyline`)
- Owner: `SusqCoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
