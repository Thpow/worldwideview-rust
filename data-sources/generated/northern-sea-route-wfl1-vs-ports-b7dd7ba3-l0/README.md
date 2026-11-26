# Northern Sea Route — VS Ports

WorldWideView Rust data-source package for `arcgis.b7dd7ba3e896.l0`.

ArcGIS FeatureServer layer 'VS_Ports' from 'Northern_Sea_Route_WFL1'. Base map of the Arctic Ocean and surrounding Polar region. This map is polar projected. It also includes different data about the Arctic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7dd7ba3e8964aac96eea60586ad0712
- Service: https://services2.arcgis.com/TSIJRCUq2X813XVI/arcgis/rest/services/Northern_Sea_Route_WFL1/FeatureServer
- Layer: `VS_Ports` (`esriGeometryPoint`)
- Owner: `NICOLE.WANTLIN_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
