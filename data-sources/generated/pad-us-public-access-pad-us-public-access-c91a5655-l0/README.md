# PAD-US Public Access: PAD-US Public Access

WorldWideView Rust data-source package for `arcgis.c91a5655a1be.l0`.

ArcGIS FeatureServer layer 'PAD-US Public Access' from 'PAD-US Public Access'. USGS Protected Areas Database of the United States (PAD-US) Public Access - Service representing general level of public access permitted in the area - Open, Restricted (permit, seasonal), Closed. Public Access Unknown areas not displayed. Use to show general categories of public access (however, not all areas have been locally reviewed). This data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c91a5655a1be428daeb778888e60db24
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/PADUS_Public_Access/FeatureServer
- Layer: `PAD-US Public Access` (`esriGeometryPolygon`)
- Owner: `mcroft@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
