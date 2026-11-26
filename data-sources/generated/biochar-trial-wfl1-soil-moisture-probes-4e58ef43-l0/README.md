# Biochar Trial — Soil Moisture Probes

WorldWideView Rust data-source package for `arcgis.4e58ef4341c8.l0`.

ArcGIS FeatureServer layer 'Soil_Moisture_Probes' from 'Biochar Trial_WFL1'. This map highlights the biochar trials on the Woodson Ranch, including where the control and biochar plots are. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4e58ef4341c8426ea50d232fecfdeacf
- Service: https://services3.arcgis.com/mtA9zsG1MSKLQNza/arcgis/rest/services/Biochar_Trial_WFL1/FeatureServer
- Layer: `Soil_Moisture_Probes` (`esriGeometryPoint`)
- Owner: `intern.rhf_mtlandreliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
