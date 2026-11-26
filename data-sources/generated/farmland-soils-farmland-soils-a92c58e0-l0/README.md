# Farmland Soils

WorldWideView Rust data-source package for `arcgis.a92c58e0d3ef.l0`.

ArcGIS FeatureServer layer 'Farmland Soils' from 'Farmland Soils'. Soils and Farmland within the Strafford Regional Planning Commission (SRPC) area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a92c58e0d3ef40a6a7d6b941d8aa82c5
- Service: https://services1.arcgis.com/NWUiNpFLGIf9gkGi/arcgis/rest/services/Farmland_Soils/FeatureServer
- Layer: `Farmland Soils` (`esriGeometryPolygon`)
- Owner: `rdewey_srpc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
