# Hydrogeology of the Adelaida Area — USGS Sites

WorldWideView Rust data-source package for `arcgis.9ea8bc66546d.l0`.

ArcGIS FeatureServer layer 'USGS Sites' from 'Hydrogeology of the Adelaida Area'. This map explores the groundwater and surface water resources of the Adelaida area of San Luis Obispo County, CA. Data layers include USGS and California Dept of Water Resources montioring sites, land use, geology, and California Department of Conservation’s Farmland Mapping and Monitoring Program (FMMP).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ea8bc66546d4c51ae9930e2629a8f97
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Hydrogeology_of_the_Adelaida_Area_WFL1/FeatureServer
- Layer: `USGS Sites` (`esriGeometryPoint`)
- Owner: `shouse@ios.doi.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
