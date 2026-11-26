# Country Demographics

WorldWideView Rust data-source package for `arcgis.6220edca1317.l0`.

ArcGIS FeatureServer layer 'Country_Demographics' from 'Country Demographics (1e)-Infant Mortality Rate (per 1,000), 2013'. Demographic data for 'Understanding World Regional Geography 1e' and 'Human Geography 11e' activities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6220edca131748fd89a17e7056c4240d
- Service: https://services1.arcgis.com/VAI453sU9tG9rSmh/arcgis/rest/services/Country_Demographics_WIL_publish/FeatureServer
- Layer: `Country_Demographics` (`esriGeometryPolygon`)
- Owner: `Maps.com_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
