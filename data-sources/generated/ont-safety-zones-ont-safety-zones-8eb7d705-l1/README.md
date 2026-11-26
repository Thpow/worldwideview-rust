# ONT Safety Zones

WorldWideView Rust data-source package for `arcgis.8eb7d705387f.l1`.

ArcGIS FeatureServer layer 'ONT_Safety_Zones' from 'ONT_Safety_Zones'. ONT Airport Safety Zones, as defined in the 2020 ALUCP. The ALUCP defines a single set of safety zones reflecting the existing and ultimate runway configurations (i.e., shows the most restrictive set of safety zones). Safety zones reflect on the likelihood of a potential aircraft accident relative to ONT, and they are based upon the generic safety 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8eb7d705387f47428f32a047de8655de
- Service: https://services3.arcgis.com/hw9dvDTLn0ngkGb1/arcgis/rest/services/ONT_Safety_Zones/FeatureServer
- Layer: `ONT_Safety_Zones` (`esriGeometryPolygon`)
- Owner: `kherkewitz_placeworks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
