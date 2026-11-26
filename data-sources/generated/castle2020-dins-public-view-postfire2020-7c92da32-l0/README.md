# Castle2020 DINS Public View — Postfire2020

WorldWideView Rust data-source package for `arcgis.7c92da327cf5.l0`.

ArcGIS FeatureServer layer 'POSTFIRE2020' from 'Castle2020_DINS_Public_View'. Castle (SQF Complex) damage inspection (DINS) database to capture the location attributes, and damage status of structures within and immediately outside of the fire perimeter.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c92da327cf5489892abbc1a3e9e16f4
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/Castle2020_DINS_Public_View/FeatureServer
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
