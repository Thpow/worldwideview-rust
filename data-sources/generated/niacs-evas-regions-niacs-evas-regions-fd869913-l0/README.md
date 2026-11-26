# NIACS EVAS regions

WorldWideView Rust data-source package for `arcgis.fd86991383f7.l0`.

ArcGIS FeatureServer layer 'NIACS_EVAS_regions' from 'NIACS EVAS regions'. A feature layer containing the Northern Institute of Applied Climate Science (NIACS) ecosystem vulnerability assessment and synthesis (EVAS) regions in the eastern United States (east of 100th meridian).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd86991383f74fc29324d017ceec6909
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NIACS_EVAS_regions/FeatureServer
- Layer: `NIACS_EVAS_regions` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
