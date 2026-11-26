# Energov AGOL — Address Points

WorldWideView Rust data-source package for `arcgis.493a13264a82.l0`.

ArcGIS FeatureServer layer 'Address_Points' from 'Energov_AGOL'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=493a13264a8247869e17d60c12a99929
- Service: https://services1.arcgis.com/59960rq18IxUcAVI/arcgis/rest/services/Energov_AGOL/FeatureServer
- Layer: `Address_Points` (`esriGeometryPoint`)
- Owner: `GISpickens`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
