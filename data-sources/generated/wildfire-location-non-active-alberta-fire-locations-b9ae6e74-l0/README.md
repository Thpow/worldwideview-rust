# Wildfire Location - Non Active — Alberta Fire Locations

WorldWideView Rust data-source package for `arcgis.b9ae6e74a752.l0`.

ArcGIS FeatureServer layer 'Alberta Fire Locations' from 'Wildfire Location - Non Active'. Wildfire Location – Non Active Fire location service represents all the non active wildfire locations that started within the Forest Protection Area (FPA) and fires outside of the FPA where Alberta Wildfire provided assistance. They include all active current-year fires and fires from previous years that were still active on January 1 of this year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b9ae6e74a75242a4a97afdf8884015ab
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/wildfire_location_non_active/FeatureServer
- Layer: `Alberta Fire Locations` (`esriGeometryPoint`)
- Owner: `WMBappServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
