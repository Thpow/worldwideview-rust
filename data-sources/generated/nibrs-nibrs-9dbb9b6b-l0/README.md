# NIBRS: nibrs

WorldWideView Rust data-source package for `arcgis.9dbb9b6bd53c.l0`.

ArcGIS FeatureServer layer 'nibrs' from 'NIBRS'. St. Louis County Police NIBRS crime data 2021-YTD

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9dbb9b6bd53c4df087138a373eea245f
- Service: https://services2.arcgis.com/w657bnjzrjguNyOy/arcgis/rest/services/crimedata2023_XYTableToPoint2/FeatureServer
- Layer: `nibrs` (`esriGeometryPoint`)
- Owner: `aorscheln_slcpd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
