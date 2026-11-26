# Washington DC Street Parking Zones — Ward 1 Parking Zones

WorldWideView Rust data-source package for `arcgis.bed05297de2b.l1`.

ArcGIS FeatureServer layer 'Ward 1 Parking Zones' from 'Washington DC Street Parking Zones'. This map shows the different parking zones located throughout the District of Columbia. Zones can be displayed based on Ward Number or on their presence in a Business Improvement District. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bed05297de2b44e8a23459c9b7037412
- Service: https://services.arcgis.com/neT9SoYxizqTHZPH/arcgis/rest/services/Washington_DC_Street_Parking_Zones/FeatureServer
- Layer: `Ward 1 Parking Zones` (`esriGeometryPolyline`)
- Owner: `samuelm.brooks@dc.gov_DCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
