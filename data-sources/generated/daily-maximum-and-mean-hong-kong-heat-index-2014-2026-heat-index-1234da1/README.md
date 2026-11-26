# Heat Index

WorldWideView Rust data-source package for `arcgis.1234da11b515.l0`.

ArcGIS FeatureServer layer ' Heat Index' from 'Daily maximum and mean Hong Kong Heat Index (2014-2026)'. This layer shows the record of daily maximum and mean Hong Kong Heat Index (2014-2026). It is a set of data made available by the Hong Kong Observatory (Item updated: 19 May, 2026).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1234da11b5154e01abcd3980f6e0e409
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Daily_maximum_and_mean_Hong_Kong_Heat_Index/FeatureServer
- Layer: ` Heat Index` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
