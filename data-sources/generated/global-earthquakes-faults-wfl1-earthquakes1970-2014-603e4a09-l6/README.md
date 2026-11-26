# Global Earthquakes Faults

WorldWideView Rust data-source package for `arcgis.603e4a09d9f1.l6`.

ArcGIS FeatureServer layer 'earthquakes1970-2014' from 'Global Earthquakes _ Faults_WFL1'. data dump for earthquakes and fault data from USGS, UNDRR 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=603e4a09d9f14353bf88d10fb37af4c0
- Service: https://services3.arcgis.com/zmk8NL9pBXO4ybJQ/arcgis/rest/services/Global_Earthquakes___Faults_WFL1/FeatureServer
- Layer: `earthquakes1970-2014` (`esriGeometryPoint`)
- Owner: `W213258041_HCCS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
