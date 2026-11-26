# Trails West

WorldWideView Rust data-source package for `arcgis.ea5131a967e0.l0`.

ArcGIS FeatureServer layer 'Trails_West' from 'Trails West'. This U.S. National Park Service layer (2023) illustrates trails used for Westward emigration and trade in the 1800s.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea5131a967e04b1aae92c2eee08bb876
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Trails_West/FeatureServer
- Layer: `Trails_West` (`esriGeometryPolyline`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
