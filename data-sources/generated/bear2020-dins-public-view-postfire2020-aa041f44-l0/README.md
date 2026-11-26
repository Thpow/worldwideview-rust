# Bear2020 DINS Public View — Postfire2020

WorldWideView Rust data-source package for `arcgis.aa041f44c487.l0`.

ArcGIS FeatureServer layer 'POSTFIRE2020' from 'Bear2020_DINS_Public_View'. Bear Fire (North Complex) damage inspection (DINS) database to capture the location attributes, and damage status of structures within and immediately outside of the fire perimeter. Public service. Credits: CAL FIRE Damage Inspection Program

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa041f44c487472fa9355471dbcdf293
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Bear_Fire2020_DINS_Public_View/FeatureServer
- Layer: `POSTFIRE2020` (`esriGeometryPoint`)
- Owner: `egis.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
