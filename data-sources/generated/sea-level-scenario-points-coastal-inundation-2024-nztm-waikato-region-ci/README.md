# Sea Level Scenario Points - Coastal Inundation - 2024 (NZTM) - Waikato Region — CIT PDWL

WorldWideView Rust data-source package for `arcgis.ecc871be2f86.l4`.

ArcGIS FeatureServer layer 'CIT_PDWL_LOCATION_POINTS_NZTM_NZVD2016' from 'Sea Level Scenario Points - Coastal Inundation - 2024 (NZTM) - Waikato Region'. Point locations that represent available sea level scenario information for the Waikato coastline relative to NZVD2016 vertical datum. Attributes include indicative sea levels for each location for; MHWS, max tide, lower and upper storm tide range, for the current climate and with 0.5 and 1 m sea level rise. Designed for use in Waikato Regional Cou

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ecc871be2f86406ca4a04a79daca64c7
- Service: https://services.arcgis.com/2bzQ0Ix3iO7MItUa/arcgis/rest/services/CIT_PDWL_LOCATION_POINTS_NZTM_NZVD2016/FeatureServer
- Layer: `CIT_PDWL_LOCATION_POINTS_NZTM_NZVD2016` (`esriGeometryPoint`)
- Owner: `WaikatoRegionalCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
