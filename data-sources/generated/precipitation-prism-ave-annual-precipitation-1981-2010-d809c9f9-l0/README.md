# Precipitation

WorldWideView Rust data-source package for `arcgis.d809c9f95f63.l0`.

ArcGIS FeatureServer layer 'PRISM Ave. Annual Precipitation 1981-2010' from 'Precipitation'. Average annual precipitation for the State of California, normalized for the 30 year period 1981-2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d809c9f95f634f049fcb30c4530b2244
- Service: https://services2.arcgis.com/32siQkg0O6da8zFF/arcgis/rest/services/Precipitation/FeatureServer
- Layer: `PRISM Ave. Annual Precipitation 1981-2010` (`esriGeometryPolygon`)
- Owner: `tcrcd.gis_TC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
