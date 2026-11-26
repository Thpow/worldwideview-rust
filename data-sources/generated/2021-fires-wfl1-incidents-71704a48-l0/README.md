# 2021 Fires — Incidents

WorldWideView Rust data-source package for `arcgis.71704a48fc43.l0`.

ArcGIS FeatureServer layer 'Incidents' from '2021 Fires_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71704a48fc4343d4a56f0401f5fca02b
- Service: https://services.arcgis.com/9ecg2KpMLcsUv1Oh/arcgis/rest/services/2021_Fires_WFL1/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `f59c141_sscmsu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
