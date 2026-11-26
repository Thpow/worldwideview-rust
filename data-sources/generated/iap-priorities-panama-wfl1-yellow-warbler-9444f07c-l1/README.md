# IAP Priorities Panama — Yellow Warbler

WorldWideView Rust data-source package for `arcgis.9444f07c4a40.l1`.

ArcGIS FeatureServer layer 'Yellow Warbler' from 'IAP Priorities Panama_WFL1'. Conservation priorities for Panama aiming to protect 10% national migrant bird populations in the nonbreeding season and 30% in the prebreeding and postbreeding migration seasons, as well as resident threatened and endemic birds (sliding target between 10 and 100% range size). Data for migratory landbirds came from eBird trends and status data, whe

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9444f07c4a404716b9a575d953fd6340
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/IAP_Priorities_Panama_WFL1/FeatureServer
- Layer: `Yellow Warbler` (`esriGeometryPoint`)
- Owner: `jorge.velasquez@audubon.org_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
