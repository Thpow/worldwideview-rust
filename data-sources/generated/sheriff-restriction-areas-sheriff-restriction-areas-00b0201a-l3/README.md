# Sheriff Restriction Areas

WorldWideView Rust data-source package for `arcgis.00b0201ac9b9.l3`.

ArcGIS FeatureServer layer 'Sheriff Restriction Areas' from 'Sheriff_Restriction_Areas'. Sheriff restriction areas in Pierce County as determined by resolution or ordinance.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00b0201ac9b9492394ad1701ecf9fdaa
- Service: https://services2.arcgis.com/1UvBaQ5y1ubjUPmd/arcgis/rest/services/Sheriff_Restriction_Areas/FeatureServer
- Layer: `Sheriff Restriction Areas` (`esriGeometryPolygon`)
- Owner: `PCWA_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
