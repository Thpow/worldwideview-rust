# BCAD and Adjacent Property Information Map — Roadway Ownership

WorldWideView Rust data-source package for `arcgis.c8c99a52b2c7.l5`.

ArcGIS FeatureServer layer 'Roadway Ownership' from 'BCAD and Adjacent Property Information Map'. On this application you will be able to view all parcels BCAD has a property interest, including currently owned and disposed properties, easements, leases, license agreements, etc. Each parcel with a BCAD property interest is assigned an individual number in order to track BCAD’s interest. Also available on this application is limited information 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8c99a52b2c74b87ab04476f4321255f
- Service: https://services6.arcgis.com/w7dJgIekDm8Jv8Bj/arcgis/rest/services/BCAD_and_Adjacent_Property_Information_Map/FeatureServer
- Layer: `Roadway Ownership` (`esriGeometryPolyline`)
- Owner: `hdesrosiers_FLL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
