# Wildfire Year-to-Date — Alberta Fire Locations

WorldWideView Rust data-source package for `arcgis.846a6651dfaf.l0`.

ArcGIS FeatureServer layer 'Alberta Fire Locations' from 'Wildfire Year-to-Date'. Wildfire Year-to-Date service represents all the active and extinguished wildfire locations that started within the Forest Protection Area (FPA) and fires outside of the FPA where Alberta Wildfire provided assistance.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=846a6651dfaf4e83a44b9e607b9ed8eb
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/Wildfire_year_to_date/FeatureServer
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
