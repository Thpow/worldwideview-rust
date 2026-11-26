# PAD-US 3.0 Public Access — Protected Areas Database of the United States (PAD-US)

WorldWideView Rust data-source package for `arcgis.3687ff551d7e.l0`.

ArcGIS FeatureServer layer 'Protected Areas Database of the United States (PAD-US) v3.0' from 'PAD-US 3.0 Public Access'. PAD-US 3.0 Public Access - Service representing general level of public access permitted in the area - Open, Restricted (permit, seasonal), Closed. Public Access Unknown areas not displayed. Use to show general categories of public access (however, not all areas have been locally reviewed).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3687ff551d7e4f0992f08419c2b29dd5
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Public_Access/FeatureServer
- Layer: `Protected Areas Database of the United States (PAD-US) v3.0` (`esriGeometryPolygon`)
- Owner: `sboyer@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
