# Airspace Parcels — Parcel Air Space

WorldWideView Rust data-source package for `arcgis.ed551f284936.l0`.

ArcGIS FeatureServer layer 'ParcelAirSpace' from 'Airspace Parcels'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed551f2849364dd8aa6abd8474b9ac90
- Service: https://services3.arcgis.com/A7O8YnTNtzRPIn7T/arcgis/rest/services/Airspace_Parcel/FeatureServer
- Layer: `ParcelAirSpace` (`esriGeometryPolygon`)
- Owner: `CNWOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
