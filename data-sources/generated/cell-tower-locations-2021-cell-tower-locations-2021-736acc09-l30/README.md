# Cell Tower Locations 2021

WorldWideView Rust data-source package for `arcgis.736acc0967c3.l30`.

ArcGIS FeatureServer layer 'Cell Tower Locations 2021' from 'Cell Tower Locations 2021'. This dataset contains point features representing the locations of cellular towers in Indiana. This data was downloaded from the US Department of Homeland Security's Homeland Infrastructure Foundation-Level Data Site in November 2023 (https://hifld-geoplatform.opendata.arcgis.com/datasets/cellular-towers/explore)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=736acc0967c34919a5a4e29a0c5db3cd
- Service: https://gisdata.in.gov/server/rest/services/Hosted/Cell_Tower_Locations_2021/FeatureServer
- Layer: `Cell Tower Locations 2021` (`esriGeometryPoint`)
- Owner: `IndianaMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
