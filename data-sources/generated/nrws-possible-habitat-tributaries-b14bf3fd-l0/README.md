# NRWS — Possible Habitat Tributaries

WorldWideView Rust data-source package for `arcgis.b14bf3fdea32.l0`.

ArcGIS FeatureServer layer 'Possible_Habitat_Tributaries' from 'NRWS'. Feature services include NRWS polygon, hydrography lines for NRWS, and possible habitat for fish.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b14bf3fdea324bb6a49f1015147e6003
- Service: https://services2.arcgis.com/LD8LGc05Tkd3FQoz/arcgis/rest/services/NRWS/FeatureServer
- Layer: `Possible_Habitat_Tributaries` (`esriGeometryPolyline`)
- Owner: `NVCOG1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
