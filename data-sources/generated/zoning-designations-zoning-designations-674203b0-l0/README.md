# Zoning Designations

WorldWideView Rust data-source package for `arcgis.674203b0dced.l0`.

ArcGIS FeatureServer layer 'Zoning_Designations' from 'Zoning Designations'. It designates the proposed general distribution, location and extent of the uses of land for urban and rural uses, where appropriate, for housing, commerce, industry, recreation, open spaces, public utilities and facilities, agriculture, forestry and other uses.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=674203b0dced4434be488cdc2ed60991
- Service: https://services6.arcgis.com/qt3UCV9x5kB4CwRA/arcgis/rest/services/Zoning_Designations/FeatureServer
- Layer: `Zoning_Designations` (`esriGeometryPolygon`)
- Owner: `KitsapCountyDCD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
