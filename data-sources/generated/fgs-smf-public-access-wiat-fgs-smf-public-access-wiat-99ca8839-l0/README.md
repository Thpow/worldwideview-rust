# FGS SMF Public Access - WIAT

WorldWideView Rust data-source package for `arcgis.99ca88395616.l0`.

ArcGIS FeatureServer layer 'FGS SMF Public Access - WIAT' from 'FGS SMF Public Access WIAT'. This dataset identifies areas approved for Public Access - WIAT under FGS. Urban woodlands are those located within one kilometre of settlements with a population of over 2000 people.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99ca8839561649d18d4b429c78d1f9bf
- Service: https://services9.arcgis.com/RCPJF8Z8BrfjscvL/arcgis/rest/services/FGS_SMF_Public_Access_WIAT/FeatureServer
- Layer: `FGS SMF Public Access - WIAT` (`esriGeometryPolygon`)
- Owner: `Scottish.Forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
