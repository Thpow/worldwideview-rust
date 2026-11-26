# Coal-Fired Power Plants

WorldWideView Rust data-source package for `arcgis.ea99bad79b5c.l0`.

ArcGIS FeatureServer layer 'CoalFiredPowerPlants' from 'Coal-Fired Power Plants'. Coal fired power plants within the United States, a subset of data from the WRI Global Power Plant Database: Global Energy Observatory, Google, KTH Royal Institute of Technology in Stockholm, Enipedia, World Resources Institute. 2018. Global Power Plant Database. Published on Resource Watch and Google Earth Engine; http://resourcewatch.org/ https:/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea99bad79b5c45f196b0cef51a73d832
- Service: https://services5.arcgis.com/hEkStteCvWjRBrR0/arcgis/rest/services/CoalFiredPowerPlants_view/FeatureServer
- Layer: `CoalFiredPowerPlants` (`esriGeometryPoint`)
- Owner: `WaterkeeperDatabase`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
