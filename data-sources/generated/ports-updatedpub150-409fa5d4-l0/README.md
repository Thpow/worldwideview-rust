# Ports — Updated Pub150

WorldWideView Rust data-source package for `arcgis.409fa5d422b0.l0`.

ArcGIS FeatureServer layer 'UpdatedPub150' from 'Ports'. Explore global trade ports with this layer from the National Geospatial-Intelligence Agency (NGA)’s World Port Index database. This 2026 layer shows the location and key characteristics of each port.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=409fa5d422b0477cae413aac54bfdef6
- Service: https://services7.arcgis.com/xuAg12SDp2ow0Fb8/arcgis/rest/services/UpdatedPub150/FeatureServer
- Layer: `UpdatedPub150` (`esriGeometryPoint`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
