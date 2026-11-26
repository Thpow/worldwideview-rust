# Caldor2021 DINS Public View — Postfire2021

WorldWideView Rust data-source package for `arcgis.ae032fb60b24.l0`.

ArcGIS FeatureServer layer 'POSTFIRE2021' from 'Caldor2021_DINS_Public_View'. Caldor damage inspection (DINS) database to capture the location attributes, and damage status of structures within and immediately outside of the fire perimeter. Public service. Credits: CAL FIRE Damage Inspection Program

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae032fb60b2445fb8bd67aace92a998c
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Caldor2021_DINS_Public_View/FeatureServer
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
