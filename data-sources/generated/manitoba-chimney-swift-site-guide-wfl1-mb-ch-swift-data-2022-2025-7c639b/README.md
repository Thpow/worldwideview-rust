# Manitoba Chimney Swift Site Guide

WorldWideView Rust data-source package for `arcgis.7c639bf2a5c5.l5`.

ArcGIS FeatureServer layer 'MB_CH_Swift_Data_2022_2025' from 'Manitoba_Chimney_Swift_Site_Guide_WFL1'. Locations of chimneys in Manitoba known to be used by Chimney Swifts (Chaetura pelagica), with a summary of the known usage for each chimney from 2022-2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c639bf2a5c54388a62cdcedb42d6ba1
- Service: https://services7.arcgis.com/xzqxqZa6yC3piq4S/arcgis/rest/services/Manitoba_Chimney_Swift_Site_Guide_WFL1/FeatureServer
- Layer: `MB_CH_Swift_Data_2022_2025` (`esriGeometryPoint`)
- Owner: `ibamanitoba`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
