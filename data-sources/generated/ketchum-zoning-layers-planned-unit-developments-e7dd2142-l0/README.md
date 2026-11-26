# Ketchum Zoning Layers — Planned Unit Developments

WorldWideView Rust data-source package for `arcgis.e7dd21424875.l0`.

ArcGIS FeatureServer layer 'Planned Unit Developments' from 'Ketchum Zoning Layers'. Includes overlay districts and zoning

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7dd214248754f859b6b6a5bca282f70
- Service: https://services1.arcgis.com/Du5HbCSCJ3Dxz51s/arcgis/rest/services/Ketchum_Zoning_Layers/FeatureServer
- Layer: `Planned Unit Developments` (`esriGeometryPolygon`)
- Owner: `ketchumgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
