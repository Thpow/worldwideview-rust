# Major Crimes By Location

WorldWideView Rust data-source package for `arcgis.2cfb256eabe4.l0`.

ArcGIS FeatureServer layer 'MajorCrimesByLocation' from 'MajorCrimesByLocation'. Major Crimes aggregates by category and policing area. Data updated monthly. Item created 9 March 2022 by the Belize Crime Observatory.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2cfb256eabe44c588387def3f8afaf99
- Service: https://services6.arcgis.com/QV9fNAxdtAsgO43U/arcgis/rest/services/MajorCrimesByLocation/FeatureServer
- Layer: `MajorCrimesByLocation` (`esriGeometryPoint`)
- Owner: `BelizeCrimeObservatory`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
