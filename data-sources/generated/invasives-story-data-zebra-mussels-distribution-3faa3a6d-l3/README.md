# Invasives Story Data — Zebra Mussels Distribution

WorldWideView Rust data-source package for `arcgis.3faa3a6dc3d1.l3`.

ArcGIS FeatureServer layer 'Zebra_Mussels_Distribution' from 'Invasives Story Data'. Collection of datasets used within maps in support of the 'What's that bug?' story.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3faa3a6dc3d14c489ae85f190cd5b23f
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Invasives_Story_Data/FeatureServer
- Layer: `Zebra_Mussels_Distribution` (`esriGeometryPoint`)
- Owner: `wdavison_Story`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
