# BioMap Core Habitat Components Source — Priority Natural Communities Core

WorldWideView Rust data-source package for `arcgis.79ddb069cd25.l1`.

ArcGIS FeatureServer layer 'Priority Natural Communities Core' from 'BioMap Core Habitat Components Source: MassGIS'. BioMap Core Habitat identifies areas that are critical for the long-term persistence of rare species, exemplary natural communities, and resilient ecosystems across the Commonwealth. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79ddb069cd2540b598550d4675bb8a4a
- Service: https://arcgisserver.digital.mass.gov/arcgisserver/rest/services/AGOL/BioMap_CoreHabitatComponents/FeatureServer
- Layer: `Priority Natural Communities Core` (`esriGeometryPolygon`)
- Owner: `MassEOEEA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
