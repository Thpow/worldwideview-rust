# Canyonlands Streams

WorldWideView Rust data-source package for `arcgis.a6c0bb8c0ae2.l0`.

ArcGIS FeatureServer layer 'Canyonlands_Streams' from 'Canyonlands_Streams'. This streams feature shows areas where water could accumulate to cause flash flooding in dry river and stream beds. These features are only to show direction of water flow and accumulation and should not be used as absolute determination of risk. Use at your own discretion. For regional analysis and display at less than 1:100,000

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6c0bb8c0ae24486bb92d5bf153fecfc
- Service: https://services4.arcgis.com/ke9hP1jUQ3CiNCMI/arcgis/rest/services/Canyonlands_Streams/FeatureServer
- Layer: `Canyonlands_Streams` (`esriGeometryPolyline`)
- Owner: `bulin.david`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
