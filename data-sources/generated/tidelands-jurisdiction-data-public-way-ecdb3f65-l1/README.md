# Tidelands Jurisdiction Data — Public Way

WorldWideView Rust data-source package for `arcgis.ecdb3f650367.l1`.

ArcGIS FeatureServer layer 'Public Way' from 'Tidelands Jurisdiction Data'. The MassDEP c. 91 Tidelands Jurisdiction data are a set of nine related data layers representing the presumed tidelands jurisdiction.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ecdb3f650367460581d4f3600821dc9d
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Tidelands_Jurisdiction_Data/FeatureServer
- Layer: `Public Way` (`esriGeometryPolyline`)
- Owner: `MassEOEEA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
