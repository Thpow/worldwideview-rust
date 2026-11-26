# W10 - Lightning Strikes — Lightning Strikes SR

WorldWideView Rust data-source package for `arcgis.6e1e2e3d2fab.l0`.

ArcGIS FeatureServer layer 'LightningStrikesSR' from 'W10 - Lightning Strikes  '. A feature layer is created for collecting data on lightning strikes in Sedona, Arizona using mobile field maps. The layer allows users to capture location and attribute information on lightning strikes, and can be used to analyze patterns and trends.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e1e2e3d2fab4bc9a2109bff22e0a5ec
- Service: https://services.arcgis.com/QPnoxtBFXm6yYtyc/arcgis/rest/services/LightningStrikesSR/FeatureServer
- Layer: `LightningStrikesSR` (`esriGeometryPoint`)
- Owner: `snramos14`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
