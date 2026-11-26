# Mining Resources — Mines in Canada

WorldWideView Rust data-source package for `arcgis.c602e82a4013.l0`.

ArcGIS FeatureServer layer 'Mines in Canada' from 'MiningResources'. The dataset is a compilation of all the active metal mines in Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c602e82a40134c4d80004c5f66dd4f07
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/MiningResources/FeatureServer
- Layer: `Mines in Canada` (`esriGeometryPoint`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
