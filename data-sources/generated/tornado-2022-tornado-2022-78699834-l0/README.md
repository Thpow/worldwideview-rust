# Tornado 2022

WorldWideView Rust data-source package for `arcgis.78699834e6ec.l0`.

ArcGIS FeatureServer layer 'Tornado 2022' from 'Tornado 2022'. The Feature Layer desinged to show the historical severe weather of tornadoes in Mississippi.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78699834e6ec4097886320162463adf8
- Service: https://services1.arcgis.com/fI7ToVSY6ywRM8Si/arcgis/rest/services/Tornado_2022/FeatureServer
- Layer: `Tornado 2022` (`esriGeometryPolyline`)
- Owner: `cdsmith@mema.ms.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
