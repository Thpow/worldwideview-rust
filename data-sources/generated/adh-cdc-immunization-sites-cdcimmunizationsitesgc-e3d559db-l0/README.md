# ADH CDC Immunization Sites — CDC Immunization Sites GC

WorldWideView Rust data-source package for `arcgis.e3d559dbb904.l0`.

ArcGIS FeatureServer layer 'CDCImmunizationSitesGC' from 'ADH_CDC_Immunization_Sites'. List of sites administering Covid-19 vaccinations, as reported to the Arkansas Department of Health.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3d559dbb90442be9583563c05d5c2fd
- Service: https://services5.arcgis.com/vlhGQkz6fSnofVMD/arcgis/rest/services/ADH_CDC_Immunization_Sites/FeatureServer
- Layer: `CDCImmunizationSitesGC` (`esriGeometryPoint`)
- Owner: `Jonny.Rogers.ADH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
