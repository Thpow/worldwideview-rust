# Stream Network 2020 in New Jersey — Stream Network 2020

WorldWideView Rust data-source package for `arcgis.1eba10191715.l20`.

ArcGIS FeatureServer layer 'Stream Network 2020' from 'Stream Network 2020 in New Jersey'. The data set will provide stream information for regulators, planners, and others interested in hydrography data. The use of the NHD data layers in hydrologic analyses will provide a means of monitoring "the health of the citizens and ecosystems of New Jersey" through the use of diverse applications. This data set is intended to serve as a resource

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1eba101917154f25a4999adabe32a1c6
- Service: https://services1.arcgis.com/QWdNfRs7lkPq4g4Q/arcgis/rest/services/Stream_Network_2020/FeatureServer
- Layer: `Stream Network 2020` (`esriGeometryPolyline`)
- Owner: `NJDEPBGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
