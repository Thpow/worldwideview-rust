# Marketed Sites

WorldWideView Rust data-source package for `arcgis.13eb94680827.l0`.

ArcGIS FeatureServer layer 'Marketed Sites' from 'Marketed Sites'. This data represents sites that have already marketed nütrino products. This data was provided by USGS - GNIS and was altered by Esri to create fictitious data for educational purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13eb946808274a5d91f12ff27029cb52
- Service: https://services.arcgis.com/do47qns6aMJJZGVK/arcgis/rest/services/Marketing/FeatureServer
- Layer: `Marketed Sites` (`esriGeometryPoint`)
- Owner: `lucinda_nutrinoenergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
