# Cooperative National Geologic Map — Faults only

WorldWideView Rust data-source package for `arcgis.8323586344b7.l1`.

ArcGIS FeatureServer layer 'Faults only' from 'Cooperative National Geologic Map: Earth's Surface Geology (v.2, 2026)'. This map shows the regional geology that is exposed at Earth’s surface. It serves as a unique overview and introduction to the Nation's geology. For a more performant viewing and data exploration experience, please visit the web application at ngmdb.usgs.gov/nationalgeology. For more site-specific information that can inform decision making, please

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8323586344b747c6b44731d399ec1307
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/National_Earth_Surface_v2/FeatureServer
- Layer: `Faults only` (`esriGeometryPolyline`)
- Owner: `drsoller@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
