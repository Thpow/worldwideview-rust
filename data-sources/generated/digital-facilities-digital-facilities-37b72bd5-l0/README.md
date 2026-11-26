# Digital Facilities

WorldWideView Rust data-source package for `arcgis.37b72bd5bccb.l0`.

ArcGIS FeatureServer layer 'Digital Facilities' from 'Digital Facilities'. This data shows existing and proposed digital facilities (data centres and internet exchanges) in WestYorkshire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37b72bd5bccb40c5b0d4a3be04074f6d
- Service: https://services5.arcgis.com/0LnAIsNYkCXAldrX/arcgis/rest/services/Digital_Facilities/FeatureServer
- Layer: `Digital Facilities` (`esriGeometryMultipoint`)
- Owner: `wycamattwhittle`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
