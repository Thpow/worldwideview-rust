# Global Power Plant Database (ian wma)

WorldWideView Rust data-source package for `arcgis.a453b9a8ccae.l0`.

ArcGIS FeatureServer layer 'GlobalPowerPlantDatabase' from 'GlobalPowerPlantDatabase'. Global Power Plant dataset includes capacity, generation, ownership, and fuel type.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a453b9a8ccae4c178ae28621c62307bf
- Service: https://services5.arcgis.com/cuQhNeNcUrgLmYGD/arcgis/rest/services/GlobalPowerPlantDatabase/FeatureServer
- Layer: `GlobalPowerPlantDatabase` (`esriGeometryPoint`)
- Owner: `ian_wma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
