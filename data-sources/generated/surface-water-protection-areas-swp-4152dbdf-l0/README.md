# Surface Water Protection Areas — SWP

WorldWideView Rust data-source package for `arcgis.4152dbdfe30e.l0`.

ArcGIS FeatureServer layer 'SWP' from 'Surface Water Protection Areas'. Created to help protect the catchment areas for surface water sources.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4152dbdfe30e4804be29ffd27a6c31e2
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/Source_Water_Protection_Areas/FeatureServer
- Layer: `SWP` (`esriGeometryPolygon`)
- Owner: `WADOHAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
