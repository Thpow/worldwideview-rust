# Canyonlands Flash Flood Zones

WorldWideView Rust data-source package for `arcgis.4b08cea7c9d4.l0`.

ArcGIS FeatureServer layer 'Canyonlands_FlashFloodZones' from 'Canyonlands_FlashFloodZones'. This buffer feature shows areas where water could accumulate to cause flash flooding in dry river and stream beds. These features are only to show direction of water flow and accumulation and should not be used as absolute determination of risk. Use at your own discretion. For regional analysis and display at less than 1:100,000

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b08cea7c9d444408ee6a614482592ab
- Service: https://services4.arcgis.com/ke9hP1jUQ3CiNCMI/arcgis/rest/services/Canyonlands_FlashFloodZones/FeatureServer
- Layer: `Canyonlands_FlashFloodZones` (`esriGeometryPolygon`)
- Owner: `bulin.david`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
