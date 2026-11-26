# South African Education District Boundaries — South African Education Districts

WorldWideView Rust data-source package for `arcgis.84c3cce18ef4.l0`.

ArcGIS FeatureServer layer 'South_African_Education_Districts' from 'South African Education District Boundaries'. This dataset demarcates the boundaries of the education districts across South Africa. Education districts differ greatly in terms of their geographical size, number of schools served and the poverty profile of communities they encompass. There are 86 districts at present, most of which are based on district municipalities or sub-divisions thereof.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84c3cce18ef44ce3874bec80a580346b
- Service: https://services7.arcgis.com/jbdCPRrwkIrZb0KZ/arcgis/rest/services/RSA_Education_Districts/FeatureServer
- Layer: `South_African_Education_Districts` (`esriGeometryPolygon`)
- Owner: `Curation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
