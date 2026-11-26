# Nursery Restoration Areas (10/01/2024)

WorldWideView Rust data-source package for `arcgis.4166eae2a176.l1`.

ArcGIS FeatureServer layer 'NurseryRestorationAreas_10012024' from 'Nursery Restoration Areas (10/01/2024)'. Nursery restoration areas are very small (individual zones are approximately 70 acres (0.1 square miles) and designed to protect underwater nursery structures and associated corals growing on them with a 600-foot (200-yard) buffer. There are 11 nursery restoration areas within the sanctuary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4166eae2a17649a89a99b617ce1e60ab
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NurseryRestorationAreas_10012024/FeatureServer
- Layer: `NurseryRestorationAreas_10012024` (`esriGeometryPolygon`)
- Owner: `Sage.Tezak_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
