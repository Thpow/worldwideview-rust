# NPS - Trails - Geographic Coordinate System — Trails

WorldWideView Rust data-source package for `arcgis.839d48f9ee70.l0`.

ArcGIS FeatureServer layer 'Trails' from 'NPS - Trails - Geographic Coordinate System'. National Park Service Public Trail Centerlines

- ArcGIS item: https://www.arcgis.com/home/item.html?id=839d48f9ee7047509d7ea9868819c978
- Service: https://mapservices.nps.gov/arcgis/rest/services/NationalDatasets/NPS_Public_Trails_Geographic/FeatureServer
- Layer: `Trails` (`esriGeometryPolyline`)
- Owner: `SvcNISCGISSQLtk@nps.doi.net_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
