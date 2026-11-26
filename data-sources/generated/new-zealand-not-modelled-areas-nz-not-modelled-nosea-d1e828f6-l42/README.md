# New Zealand Not Modelled Areas — NZ Not Modelled NoSea

WorldWideView Rust data-source package for `arcgis.d1e828f69c97.l42`.

ArcGIS FeatureServer layer 'NZ_Not_Modelled_NoSea' from 'New Zealand Not Modelled Areas'. Polygon coverage of New Zealand areas identified as not modelled in a flood-related dataset. The layer supports mapping, coverage review, and spatial context for flood planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1e828f69c974e0f851ef25f7c0cb24d
- Service: https://services3.arcgis.com/fp1tibNcN9mbExhG/arcgis/rest/services/NZ_Not_Modelled/FeatureServer
- Layer: `NZ_Not_Modelled_NoSea` (`esriGeometryPolygon`)
- Owner: `sturmanjd_NIWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
