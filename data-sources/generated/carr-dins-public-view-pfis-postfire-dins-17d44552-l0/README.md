# Carr DINS Public View — PFIS.Postfire DINS

WorldWideView Rust data-source package for `arcgis.17d44552e0ea.l0`.

ArcGIS FeatureServer layer 'PFIS.POSTFIRE_DINS' from 'Carr_DINS_Public_View'. Carr damage inspection (DINS) database to capture the location attributes, and damage status of structures within and immediately outside of the fire perimeter. Public service. Credits: CAL FIRE Damage Inspection Program

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17d44552e0ea4c6ab2c43e80246e05b9
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Carr2018_DINS_Public_View/FeatureServer
- Layer: `PFIS.POSTFIRE_DINS` (`esriGeometryPoint`)
- Owner: `dins.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
