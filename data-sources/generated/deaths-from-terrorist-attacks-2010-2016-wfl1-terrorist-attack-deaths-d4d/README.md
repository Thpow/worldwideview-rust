# Terrorist Attack Deaths

WorldWideView Rust data-source package for `arcgis.d4d83c26d34b.l0`.

ArcGIS FeatureServer layer 'Terrorist Attack Deaths' from 'Deaths_from_Terrorist_Attacks_2010_2016_WFL1'. Shows overall deaths from terrorist attacks by country.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4d83c26d34b4de4a8a014a35f5f862e
- Service: https://services6.arcgis.com/uIG402vbYOBkQ2US/arcgis/rest/services/Deaths_from_Terrorist_Attacks_2010_2016_WFL1/FeatureServer
- Layer: `Terrorist Attack Deaths` (`esriGeometryPolygon`)
- Owner: `NPRE_03`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
