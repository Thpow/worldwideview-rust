# Crowded Airspace — 1,000,000 or more

WorldWideView Rust data-source package for `arcgis.ca530beaf62d.l0`.

ArcGIS FeatureServer layer '1,000,000 or more' from 'Crowded Airspace_WFL1'. Locations of Airports and other aeronautical bases. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca530beaf62d41fdbf711cfde591e493
- Service: https://services7.arcgis.com/bArMqVntXvGojzII/arcgis/rest/services/Crowded_Airspace_WFL1/FeatureServer
- Layer: `1,000,000 or more` (`esriGeometryPoint`)
- Owner: `Schaaf_spring25`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
