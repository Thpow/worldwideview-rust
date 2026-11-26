# Tamarack2021 DINS Public View — Postfire2021

WorldWideView Rust data-source package for `arcgis.46ed3b06e952.l0`.

ArcGIS FeatureServer layer 'POSTFIRE2021' from 'Tamarack2021_DINS_Public_View'. Tamarack damage inspection (DINS) database to capture the location attributes, and damage status of structures within and immediately outside of the fire perimeter. Public service. Credits: CAL FIRE Damage Inspection Program

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46ed3b06e95247ccb607e59e37da44ba
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/POSTFIRE2021_Tamarack_Public/FeatureServer
- Layer: `POSTFIRE2021` (`esriGeometryPoint`)
- Owner: `dins.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
