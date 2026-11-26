# Current lightning view — weather lightning current fmi

WorldWideView Rust data-source package for `arcgis.ebdaafe75259.l0`.

ArcGIS FeatureServer layer 'weather_lightning_current_fmi' from 'Current lightning view'. Real time lightning observations from NORDLIS lightning location network. Data is updated every 15 minutes showing last 60 minutes of data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ebdaafe752594a4b9678a8d050f289b1
- Service: https://services.arcgis.com/4PuGhqdWG1FwH2Yk/arcgis/rest/services/Current_lightning_view/FeatureServer
- Layer: `weather_lightning_current_fmi` (`esriGeometryPoint`)
- Owner: `suojanen_demo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
