# NOAA - Coral Reef Disease Observations — Coral Diseases

WorldWideView Rust data-source package for `arcgis.41b7ae67a350.l0`.

ArcGIS FeatureServer layer 'CoralDiseases' from 'NOAA - Coral Reef Disease Observations'. Catalogued locations of coral disease outbreaks, along with year of outbreak and species of coral affected.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41b7ae67a350415f991e0949466f49bb
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Coral_Reef_Diseasesv2/FeatureServer
- Layer: `CoralDiseases` (`esriGeometryPoint`)
- Owner: `esri_nonprof_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
