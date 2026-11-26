# Rain Isohyets

WorldWideView Rust data-source package for `arcgis.c387e653969f.l0`.

ArcGIS FeatureServer layer 'Rain_Isohyets' from 'Rain Isohyets'. These are rain isohyets in support of the SCVURPPP program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c387e653969f4b1dbb026a5e0a283672
- Service: https://services2.arcgis.com/tcv2cMrq63AgvbHF/arcgis/rest/services/Rain_Isohyets/FeatureServer
- Layer: `Rain_Isohyets` (`esriGeometryPolygon`)
- Owner: `SCC.Planning.Office`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
