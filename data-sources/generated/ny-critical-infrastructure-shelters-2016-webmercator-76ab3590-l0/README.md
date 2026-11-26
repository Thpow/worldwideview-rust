# NY Critical Infrastructure — Shelters 2016 WebMercator

WorldWideView Rust data-source package for `arcgis.76ab35901369.l0`.

ArcGIS FeatureServer layer 'Shelters_2016_WebMercator' from 'NY_Critical_Infrastructure'. This map displays the critical infrastructure in the State of New York.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76ab3590136941bbb8e5fb4e854f7b17
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/NY_Critical_Infrastructure/FeatureServer
- Layer: `Shelters_2016_WebMercator` (`esriGeometryPoint`)
- Owner: `FEMA_Region2_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
