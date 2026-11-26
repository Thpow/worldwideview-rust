# DINS 2025 Palisades Public View — Postfire

WorldWideView Rust data-source package for `arcgis.c336759e4576.l0`.

ArcGIS FeatureServer layer 'POSTFIRE' from 'DINS 2025 Palisades Public View'. Damage Inspection (DINS) database for documenting structures damaged and destroyed by wildland fire. This is the database for the 2025 Palisades Incident. Public service. Credits: CAL FIRE Damage Inspection Program

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c336759e45764c45861a1e62c4c5e2db
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/DINS_2025_Palisades_Public_View/FeatureServer
- Layer: `POSTFIRE` (`esriGeometryPoint`)
- Owner: `dins.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
