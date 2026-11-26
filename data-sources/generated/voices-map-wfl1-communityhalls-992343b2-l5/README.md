# Voices Map — Community Halls

WorldWideView Rust data-source package for `arcgis.992343b2f9a3.l5`.

ArcGIS FeatureServer layer 'CommunityHalls' from 'Voices Map_WFL1'. Asset Map for Voices for Sustainable Environments and Communities located in the Lower Saint John River Region. This was part of the vulnerability assessment and includes critical infrastructure such as hospitals, first responders, gas stations, grocery stores, care homes, and schools. These locations are essential when considering facilities that 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=992343b2f9a345d0b77499aa71801f9e
- Service: https://services1.arcgis.com/56dETZIzFXStwLka/arcgis/rest/services/Voices_Map_WFL1/FeatureServer
- Layer: `CommunityHalls` (`esriGeometryPoint`)
- Owner: `Wpnoke44`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
