# ETA terrorist attacks — Sheet1

WorldWideView Rust data-source package for `arcgis.7c293cd74b2f.l0`.

ArcGIS FeatureServer layer 'Sheet1' from 'ETA terrorist attacks'. This layer was created using data from the Global Terrorism Database. It contains data on terrorist attacks committed by the Basque terrorist group Euskadi Ta Askatasuna (ETA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c293cd74b2f46b7999dae982f2d7290
- Service: https://services6.arcgis.com/hjlNZdFx5BO3cRtw/arcgis/rest/services/ETA_terrorist_attaks/FeatureServer
- Layer: `Sheet1` (`esriGeometryPoint`)
- Owner: `ellane2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
