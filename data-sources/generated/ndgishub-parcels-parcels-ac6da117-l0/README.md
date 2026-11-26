# NDGISHUB Parcels: Parcels

WorldWideView Rust data-source package for `arcgis.ac6da1176038.l0`.

ArcGIS FeatureServer layer 'Parcels' from 'NDGISHUB Parcels'. Parcel boundary data for the State Parcel Program. The goal of the State Parcel Program is to maintain an accurate, publicly accessible, statewide parcel dataset that supports the State of North Dakota business needs. Local government is and will remain as the primary custodians of their parcel data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac6da1176038457db16e8debe3f1abaf
- Service: https://services1.arcgis.com/GOcSXpzwBHyk2nog/arcgis/rest/services/NDGISHUB_Parcels/FeatureServer
- Layer: `Parcels` (`esriGeometryPolygon`)
- Owner: `NDGISHub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
